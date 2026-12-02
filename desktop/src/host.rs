use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::thread;

use gpui_kit::{
  AppContext, AsyncApp, Bounds, Entity, GraphicalEnvironment, QuitMode, TitlebarOptions,
  WindowBounds, WindowOptions, WindowVisibility, WindowingRequest, px, size,
};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
  CreateEventW, CreateMutexW, INFINITE, SetEvent, WaitForMultipleObjects,
};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows::core::{PCWSTR, w};

use crate::language::Language;
use crate::service::SoundTrackService;
use crate::ui::{Console, Mixer};

#[derive(Clone, Copy)]
enum Command {
  Open,
  Background,
  Quit,
}

struct Instance {
  _mutex: OwnedHandle,
  open: OwnedHandle,
  quit: OwnedHandle,
}

impl Instance {
  fn claim(command: Command) -> windows::core::Result<Option<Self>> {
    // Create both events before claiming the instance so a concurrent launch can signal it.
    let open =
      unsafe { CreateEventW(None, false, false, w!("Local\\com.colaace.soundtrack.open"))? };
    let open = unsafe { OwnedHandle::from_raw_handle(open.0) };
    let quit =
      unsafe { CreateEventW(None, false, false, w!("Local\\com.colaace.soundtrack.quit"))? };
    let quit = unsafe { OwnedHandle::from_raw_handle(quit.0) };
    let mutex = unsafe { CreateMutexW(None, false, w!("Local\\com.colaace.soundtrack.instance"))? };
    let exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    let mutex = unsafe { OwnedHandle::from_raw_handle(mutex.0) };

    if exists {
      match command {
        Command::Open => unsafe { SetEvent(HANDLE(open.as_raw_handle()))? },
        Command::Quit => unsafe { SetEvent(HANDLE(quit.as_raw_handle()))? },
        Command::Background => {}
      }
      return Ok(None);
    }

    Ok(match command {
      Command::Quit => None,
      _ => Some(Self {
        _mutex: mutex,
        open,
        quit,
      }),
    })
  }

  fn listen(self, commands: async_channel::Sender<Command>) -> OwnedHandle {
    let Self { _mutex, open, quit } = self;
    thread::spawn(move || {
      let events = [HANDLE(quit.as_raw_handle()), HANDLE(open.as_raw_handle())];
      loop {
        let event = unsafe { WaitForMultipleObjects(&events, false, INFINITE) };
        let command = match event.0 - WAIT_OBJECT_0.0 {
          0 => Command::Quit,
          1 => Command::Open,
          _ => break,
        };
        if commands.send_blocking(command).is_err() || matches!(command, Command::Quit) {
          break;
        }
      }
    });
    _mutex
  }
}

pub fn run() -> Result<(), String> {
  let mut command = Command::Open;
  for arg in std::env::args_os().skip(1) {
    match arg.to_str() {
      Some("--shutdown") => {
        command = Command::Quit;
        break;
      }
      Some("--background") => command = Command::Background,
      _ => {}
    }
  }
  let Some(instance) = Instance::claim(command).map_err(|error| error.to_string())? else {
    return Ok(());
  };

  let service = SoundTrackService::new()?;
  let language = service.language()?;
  let (commands, requests) = async_channel::unbounded();
  let _instance = instance.listen(commands.clone());
  if matches!(command, Command::Open) {
    let _ = commands.try_send(command);
  }

  gpui_kit::application()
    .with_assets(gpui_kit::assets::Assets)
    .with_quit_mode(QuitMode::Explicit)
    .with_windowing(WindowingRequest::Headless)
    .run(move |cx| {
      gpui_kit::init(cx);
      language.apply_to_components();
      gpui_kit::component::Theme::change(gpui_kit::component::ThemeMode::Dark, None, cx);
      let (tray, open_item, quit_item) = match create_tray(commands.clone(), language) {
        Ok(tray) => tray,
        Err(error) => {
          show_error(&format!(
            "{} {error}",
            language.text(
              "无法创建系统托盘。",
              "Could not create the system tray icon."
            )
          ));
          cx.quit();
          return;
        }
      };
      service.start();
      let mixer = cx.new(|_| Mixer::new(service, language));
      let mut tray_language = language;
      let tray_labels = cx.observe(&mixer, move |mixer, cx| {
        let language = mixer.read(cx).language;
        if language != tray_language {
          tray_language = language;
          open_item.set_text(language.text("打开 SoundTrack", "Open SoundTrack"));
          quit_item.set_text(language.text("退出 SoundTrack", "Quit SoundTrack"));
        }
      });

      cx.spawn(async move |cx| {
        let _tray_labels = tray_labels;
        while let Ok(command) = requests.recv().await {
          match command {
            Command::Open => {
              if let Err(error) = open_console(&mixer, &commands, cx).await {
                let language = cx.update(|cx| mixer.read(cx).language);
                show_error(&format!(
                  "{} {error}",
                  language.text(
                    "无法打开 SoundTrack 窗口。",
                    "Could not open the SoundTrack window."
                  )
                ));
              }
            }
            Command::Quit => {
              let drained = cx.update(|cx| mixer.update(cx, |mixer, cx| mixer.flush_controls(cx)));
              let _ = drained.recv().await;
              cx.update(|cx| cx.quit());
              break;
            }
            Command::Background => {}
          }
        }
        drop(tray);
      })
      .detach();
    });
  Ok(())
}

async fn open_console(
  mixer: &Entity<Mixer>,
  commands: &async_channel::Sender<Command>,
  cx: &mut AsyncApp,
) -> gpui_kit::Result<()> {
  if let Some(window) = cx.update(|cx| cx.windows().first().copied()) {
    return cx.update(|cx| window.update(cx, |_, window, _| window.activate_window()));
  }
  if cx.update(|cx| cx.graphical_environment()).is_none() {
    cx.update(|cx| {
      cx.request_windowing(WindowingRequest::Windowed(GraphicalEnvironment::detect()))
    })
    .await?;
  }
  cx.update(|cx| {
    let options = WindowOptions {
      window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
        None,
        size(px(1120.), px(780.)),
        cx,
      ))),
      window_min_size: Some(size(px(760.), px(620.))),
      titlebar: Some(TitlebarOptions {
        title: Some("SoundTrack".into()),
        ..Default::default()
      }),
      ..Default::default()
    };
    let commands = commands.clone();
    gpui_kit::open_window(options, cx, |window, cx| {
      window.on_window_should_close(cx, move |_, _| {
        let _ = commands.try_send(Command::Quit);
        false
      });
      window
        .observe_window_visibility(|visibility, window, _| {
          if visibility == WindowVisibility::Hidden {
            window.remove_window();
          }
        })
        .detach();
      cx.new(|cx| Console::new(mixer.clone(), window, cx))
    })?;
    Ok(())
  })
}

fn create_tray(
  commands: async_channel::Sender<Command>,
  language: Language,
) -> gpui_kit::Result<(TrayIcon, MenuItem, MenuItem)> {
  let pixels = image::load_from_memory(include_bytes!("../icons/tray-icon.png"))?.into_rgba8();
  let (width, height) = pixels.dimensions();
  let icon = Icon::from_rgba(pixels.into_raw(), width, height)?;
  let menu = Menu::new();
  let open_item = MenuItem::with_id(
    "open",
    language.text("打开 SoundTrack", "Open SoundTrack"),
    true,
    None,
  );
  let quit_item = MenuItem::with_id(
    "quit",
    language.text("退出 SoundTrack", "Quit SoundTrack"),
    true,
    None,
  );
  menu.append(&open_item)?;
  menu.append(&quit_item)?;
  let tray_commands = commands.clone();
  TrayIconEvent::set_event_handler(Some(move |event| {
    if matches!(
      event,
      TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
      }
    ) {
      let _ = tray_commands.try_send(Command::Open);
    }
  }));
  MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
    let command = match event.id.as_ref() {
      "open" => Command::Open,
      "quit" => Command::Quit,
      _ => return,
    };
    let _ = commands.try_send(command);
  }));
  let tray = TrayIconBuilder::new()
    .with_tooltip("SoundTrack")
    .with_icon(icon)
    .with_menu(Box::new(menu))
    .with_menu_on_left_click(false)
    .build()?;
  Ok((tray, open_item, quit_item))
}

pub fn show_error(message: &str) {
  eprintln!("{message}");
  let message = message.encode_utf16().chain([0]).collect::<Vec<_>>();
  unsafe {
    MessageBoxW(
      None,
      PCWSTR(message.as_ptr()),
      w!("SoundTrack"),
      MB_OK | MB_ICONERROR,
    )
  };
}
