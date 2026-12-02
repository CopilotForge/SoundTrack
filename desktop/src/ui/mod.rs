mod mixer;

use std::time::Duration;

use gpui_kit::base::StyledExt;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState, SliderValue};
use gpui_kit::component::{Disableable, IconName, IndexPath, Sizable, WindowExt};
use gpui_kit::{
  Context, Entity, IntoElement, Render, SharedString, Subscription, Task, Window, div, prelude::*,
  px, relative, rgb,
};

use crate::language::{ActionError, Language};
use crate::model::{AppSnapshot, ApplicationSummary, Route, RouteMeter};
use mixer::Action;
pub use mixer::Mixer;

const BACKGROUND: u32 = 0x10131c;
const PANEL: u32 = 0x181e2a;
const INSET: u32 = 0x131925;
const BORDER: u32 = 0x30394b;
const TEXT: u32 = 0xf0f3fa;
const SECONDARY: u32 = 0xa8b4ca;
const WARNING: u32 = 0xffbf87;

pub struct Console {
  mixer: Entity<Mixer>,
  language: Language,
  snapshot: AppSnapshot,
  search: Entity<InputState>,
  sliders: [Entity<SliderState>; 3],
  meters: [Entity<Meter>; 3],
  add_route: Entity<SelectState<Vec<SharedString>>>,
  refreshing: bool,
  updating_fallback: bool,
  adding: bool,
  add_error: Option<ActionError>,
  _subscriptions: Vec<Subscription>,
  _poll: Task<()>,
}

impl Console {
  pub fn new(mixer: Entity<Mixer>, window: &mut Window, cx: &mut Context<Self>) -> Self {
    let service = mixer.read(cx).service.clone();
    let language = mixer.read(cx).language;
    let snapshot = service.snapshot().expect("read SoundTrack state");
    let search = cx.new(|cx| InputState::new(window, cx).placeholder(search_placeholder(language)));
    let add_route = cx.new(|cx| {
      SelectState::new(
        Route::ALL
          .map(|route| SharedString::from(route.label()))
          .to_vec(),
        Some(IndexPath::default()),
        window,
        cx,
      )
    });
    let mut subscriptions = vec![
      cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
        if matches!(event, InputEvent::Change) {
          cx.notify();
        }
      }),
      cx.observe_in(&mixer, window, |this, _, window, cx| {
        this.sync_language(window, cx);
        this.sync_sliders(window, cx);
        cx.notify();
      }),
    ];
    let sliders = Route::ALL.map(|route| {
      let (gain, _) = mixer.read(cx).controls(route);
      let slider = cx.new(|_| {
        SliderState::new()
          .min(0.)
          .max(100.)
          .step(1.)
          .default_value(f32::from(gain))
      });
      subscriptions.push(cx.subscribe(&slider, move |this, _, event, cx| {
        if let SliderEvent::Change(SliderValue::Single(gain)) = event {
          this.mixer.update(cx, |mixer, cx| {
            let (_, muted) = mixer.controls(route);
            mixer.change_controls(route, gain.round() as u8, muted, cx);
          });
        }
      }));
      slider
    });
    let meters = service
      .meters()
      .map(|reading| cx.new(|_| Meter { reading, language }));
    let poll = {
      let meters = meters.each_ref().map(Entity::downgrade);
      let executor = cx.background_executor().clone();
      cx.spawn(async move |console, cx| {
        let mut tick = 0;
        loop {
          executor.timer(Duration::from_millis(100)).await;
          for (entity, next) in meters.iter().zip(service.meters()) {
            let _ = entity.update(cx, |meter, cx| {
              if meter.reading != next {
                meter.reading = next;
                cx.notify();
              }
            });
          }
          tick += 1;
          if tick == 9 {
            tick = 0;
            if let Ok(snapshot) = service.snapshot() {
              let _ = console.update(cx, |this, cx| this.apply_snapshot(snapshot, cx));
            }
          }
        }
      })
    };

    Self {
      mixer,
      language,
      snapshot,
      search,
      sliders,
      meters,
      add_route,
      refreshing: false,
      updating_fallback: false,
      adding: false,
      add_error: None,
      _subscriptions: subscriptions,
      _poll: poll,
    }
  }

  fn apply_snapshot(&mut self, snapshot: AppSnapshot, cx: &mut Context<Self>) {
    if self.snapshot != snapshot {
      self.snapshot = snapshot;
      cx.notify();
    }
  }

  fn sync_sliders(&self, window: &mut Window, cx: &mut Context<Self>) {
    for (route, slider) in Route::ALL.into_iter().zip(&self.sliders) {
      let (gain, _) = self.mixer.read(cx).controls(route);
      let value = SliderValue::Single(f32::from(gain));
      if slider.read(cx).value() != value {
        slider.update(cx, |slider, cx| slider.set_value(value, window, cx));
      }
    }
  }

  fn sync_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let language = self.mixer.read(cx).language;
    if language == self.language {
      return;
    }
    self.language = language;
    self.search.update(cx, |search, cx| {
      search.set_placeholder(search_placeholder(language), window, cx);
    });
    for meter in &self.meters {
      meter.update(cx, |meter, cx| {
        meter.language = language;
        cx.notify();
      });
    }
  }

  fn run_action(&mut self, action: Action, cx: &mut Context<Self>) {
    let refresh = matches!(action, Action::Refresh);
    let fallback = matches!(action, Action::FileNameFallback(_));
    self.refreshing |= refresh;
    self.updating_fallback |= fallback;
    let reply = self.mixer.update(cx, |mixer, cx| {
      mixer.error = None;
      cx.notify();
      mixer.submit(action)
    });
    cx.spawn(async move |console, cx| {
      let result = reply.recv().await;
      let _ = console.update(cx, |this, cx| {
        if refresh {
          this.refreshing = false;
        }
        if fallback {
          this.updating_fallback = false;
        }
        match result {
          Ok(Ok(_)) => {
            if let Ok(snapshot) = this.mixer.read(cx).service.snapshot() {
              this.apply_snapshot(snapshot, cx);
            }
          }
          Ok(Err(error)) => this.mixer.update(cx, |mixer, cx| {
            mixer.error = Some(error);
            cx.notify();
          }),
          Err(_) => {}
        }
        cx.notify();
      });
    })
    .detach();
    cx.notify();
  }

  fn open_add_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.add_error = None;
    let console = cx.entity().downgrade();
    window.open_dialog(cx, move |dialog, _, cx| {
      let Some(owner) = console.upgrade() else {
        return dialog;
      };
      let language = owner.read(cx).language;
      let console = console.clone();
      dialog
        .title(language.text("添加离线应用", "Add offline app"))
        .width(px(440.))
        .content(move |content, _, cx| {
          let Some(console) = console.upgrade() else {
            return content;
          };
          let this = console.read(cx);
          let button_owner = console.downgrade();
          content.child(
            div()
              .flex()
              .flex_col()
              .gap_3()
              .child(language.text(
                "为尚未运行的程序指定路由，程序启动后自动应用。",
                "Choose the route to use when the app starts.",
              ))
              .child(
                div()
                  .text_sm()
                  .child(language.text("默认路由", "Default route")),
              )
              .child(Select::new(&this.add_route))
              .child(
                Button::new("choose-exe")
                  .label(language.text("选择 .exe 文件", "Choose .exe file"))
                  .primary()
                  .loading(this.adding)
                  .on_click(move |_, window, cx| {
                    let _ = button_owner.update(cx, |this, cx| this.choose_exe(window, cx));
                  }),
              )
              .when_some(this.add_error.as_ref(), |body, error| {
                body.child(
                  div()
                    .text_color(rgb(WARNING))
                    .child(error.message(language)),
                )
              })
              .child(div().text_xs().text_color(rgb(SECONDARY)).child(format!(
                "{} {}",
                language.text("配置保存于", "Settings saved to"),
                this.snapshot.config_path,
              ))),
          )
        })
    });
  }

  fn choose_exe(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let language = self.language;
    let route = Route::ALL[self
      .add_route
      .read(cx)
      .selected_index(cx)
      .unwrap_or_default()
      .row];
    let picker = rfd::AsyncFileDialog::new()
      .set_title(language.text("选择 Windows 应用程序", "Choose a Windows app"))
      .add_filter(language.text("Windows 应用程序", "Windows apps"), &["exe"])
      .set_parent(window)
      .pick_file();
    let mixer = self.mixer.clone();
    self.adding = true;
    self.add_error = None;
    cx.notify();
    window.refresh();
    cx.spawn_in(window, async move |console, cx| {
      let result = if let Some(file) = picker.await {
        let path = file.path().to_string_lossy().into_owned();
        let reply = cx.update(|_, cx| mixer.read(cx).submit(Action::Add(path, route)));
        match reply {
          Ok(reply) => reply.recv().await.ok(),
          Err(_) => None,
        }
      } else {
        None
      };
      let _ = cx.update(|window, cx| {
        let _ = console.update(cx, |this, cx| {
          this.adding = false;
          match result {
            Some(Ok(snapshot)) => {
              this.apply_snapshot(snapshot, cx);
              if window.has_active_dialog(cx) {
                window.close_dialog(cx);
              }
            }
            Some(Err(error)) => this.add_error = Some(error),
            None => {}
          }
          cx.notify();
          window.refresh();
        });
      });
    })
    .detach();
  }

  fn route_panel(
    &self,
    route: Route,
    applications: &[&ApplicationSummary],
    has_query: bool,
    cx: &Context<Self>,
  ) -> impl IntoElement {
    let language = self.language;
    let index = route as usize;
    let (gain, muted) = self.mixer.read(cx).controls(route);
    let (subtitle, accent) = match route {
      Route::Game => (
        language.text("游戏与默认应用", "Games and default apps"),
        0x80b7ff,
      ),
      Route::Media => (
        language.text("音乐、视频与浏览器", "Music, video, and browsers"),
        0xbea3ff,
      ),
      Route::Voice => (
        language.text("语音与通话应用", "Voice chat and calls"),
        0x68dec1,
      ),
    };
    let sessions = applications
      .iter()
      .map(|app| app.session_count)
      .sum::<usize>();
    div()
      .flex_1()
      .min_w_0()
      .flex()
      .flex_col()
      .gap_4()
      .p_4()
      .rounded_xl()
      .border_1()
      .border_color(rgb(BORDER))
      .bg(rgb(PANEL))
      .child(
        div()
          .flex()
          .justify_between()
          .items_start()
          .gap_2()
          .child(
            div()
              .flex()
              .gap_3()
              .items_center()
              .child(div().w(px(3.)).h(px(34.)).bg(rgb(accent)).rounded_full())
              .child(
                div()
                  .child(div().text_xl().font_semibold().child(route.label()))
                  .child(div().text_xs().text_color(rgb(SECONDARY)).child(subtitle)),
              ),
          )
          .child(
            div()
              .text_sm()
              .text_color(rgb(accent))
              .child(language.app_count(applications.len())),
          ),
      )
      .child(self.meters[index].clone())
      .child(
        div()
          .flex()
          .gap_2()
          .items_center()
          .child(
            Button::new(("mute", index))
              .small()
              .label(if muted {
                language.text("取消静音", "Unmute")
              } else {
                language.text("静音", "Mute")
              })
              .on_click(cx.listener(move |this, _, _, cx| {
                this.mixer.update(cx, |mixer, cx| {
                  let (gain, muted) = mixer.controls(route);
                  mixer.change_controls(route, gain, !muted, cx);
                });
              })),
          )
          .child(div().flex_1().min_w_0().child(
            Slider::new(&self.sliders[index]).accessibility_label(format!(
              "{} {}",
              route.label(),
              language.text("音量", "volume")
            )),
          ))
          .child(
            div()
              .w(px(42.))
              .text_right()
              .text_sm()
              .child(format!("{gain}%")),
          ),
      )
      .child(
        div()
          .flex()
          .flex_col()
          .gap_2()
          .min_h(px(102.))
          .when(applications.is_empty(), |list| {
            list.child(
              div()
                .flex()
                .items_center()
                .justify_center()
                .min_h(px(102.))
                .rounded_lg()
                .bg(rgb(INSET))
                .text_sm()
                .text_color(rgb(SECONDARY))
                .child(if has_query {
                  language.text("没有匹配的应用", "No matching apps")
                } else {
                  language.text("等待应用播放声音", "Waiting for apps to play audio")
                }),
            )
          })
          .children(
            applications
              .iter()
              .map(|application| self.application_row(application, cx)),
          ),
      )
      .child(
        div()
          .mt_auto()
          .border_t_1()
          .border_color(rgb(BORDER))
          .pt_3()
          .text_xs()
          .text_color(rgb(SECONDARY))
          .child(language.session_count(sessions)),
      )
  }

  fn application_row(&self, app: &ApplicationSummary, cx: &Context<Self>) -> impl IntoElement {
    let language = self.language;
    let name = app
      .name
      .as_deref()
      .unwrap_or_else(|| language.unknown_app());
    let subtitle = if !app.online {
      language.text("离线规则", "Offline rule").to_string()
    } else {
      app
        .window_title
        .clone()
        .or_else(|| app.file_name.clone())
        .unwrap_or_else(|| language.process_count(app.pids.len()))
    };
    let move_tooltip = match language {
      Language::Chinese => format!("为 {name} 切换路由"),
      Language::English => format!("Change route for {name}"),
    };
    let move_id = app.id.clone();
    let exclude_id = app.id.clone();
    let remove_id = app.id.clone();
    let console = cx.entity().downgrade();
    let current = app.route;
    let excluded = app.excluded;

    div()
      .flex()
      .flex_col()
      .gap_2()
      .rounded_lg()
      .bg(rgb(INSET))
      .p_3()
      .child(
        div()
          .flex()
          .min_w_0()
          .items_center()
          .gap_2()
          .child(
            div()
              .flex_1()
              .min_w_0()
              .truncate()
              .font_semibold()
              .child(name.to_string()),
          )
          .child(
            div()
              .text_xs()
              .text_color(rgb(SECONDARY))
              .child(if app.automatic {
                language.text("自动", "Auto")
              } else {
                language.text("规则", "Rule")
              }),
          ),
      )
      .child(
        div()
          .truncate()
          .text_xs()
          .text_color(rgb(SECONDARY))
          .child(subtitle),
      )
      .when_some(
        app
          .conflict
          .map(|conflict| conflict.message(language).to_string())
          .or_else(|| {
            app
              .capture_error
              .as_ref()
              .map(|error| error.message(language))
          }),
        |row, warning| row.child(div().text_xs().text_color(rgb(WARNING)).child(warning)),
      )
      .child(
        div()
          .flex()
          .flex_wrap()
          .gap_1()
          .when(!excluded, |div| {
            div.child(
              Button::new(SharedString::from(format!("route-{}", app.id)))
                .small()
                .label(current.label())
                .icon(IconName::ChevronDown)
                .tooltip(move_tooltip)
                .disabled(app.capture_error.is_some())
                .dropdown_menu(move |menu, _, _| {
                  Route::ALL.into_iter().fold(menu, |menu, route| {
                    let console = console.clone();
                    let id = move_id.clone();
                    menu.item(
                      PopupMenuItem::new(route.label())
                        .checked(route == current)
                        .on_click(move |_, _, cx| {
                          let _ = console.update(cx, |this, cx| {
                            this.run_action(Action::Move(id.clone(), route), cx);
                          });
                        }),
                    )
                  })
                }),
            )
          })
          .child(
            Button::new(SharedString::from(format!("exclude-{}", app.id)))
              .small()
              .ghost()
              .label(if excluded {
                language.text("恢复捕获", "Resume capture")
              } else {
                language.text("排除", "Exclude")
              })
              .on_click(cx.listener(move |this, _, _, cx| {
                this.run_action(Action::Exclude(exclude_id.clone(), !excluded), cx);
              })),
          )
          .when(!app.automatic, |div| {
            div.child(
              Button::new(SharedString::from(format!("reset-{}", app.id)))
                .small()
                .ghost()
                .label(if excluded {
                  language.text("删除规则", "Delete rule")
                } else {
                  language.text("恢复默认", "Restore default")
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                  this.run_action(Action::Remove(remove_id.clone()), cx);
                })),
            )
          }),
      )
  }
}

impl Render for Console {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let language = self.language;
    let query = self.search.read(cx).value().trim().to_lowercase();
    let mut routed: [Vec<&ApplicationSummary>; 3] = Default::default();
    let mut excluded = Vec::new();
    let mut total = 0;
    for app in &self.snapshot.applications {
      if !app.excluded {
        total += 1;
      }
      if !matches_search(app, &query, language) {
        continue;
      }
      if app.excluded {
        excluded.push(app);
      } else {
        routed[app.route as usize].push(app);
      }
    }
    let (status, status_color) = if self.snapshot.capture_available {
      (
        language.text("音频捕获已就绪", "Audio capture ready"),
        0x68dec1,
      )
    } else if self.snapshot.capture_supported {
      (
        language.text("音频捕获尚未就绪", "Audio capture unavailable"),
        WARNING,
      )
    } else {
      (
        language.text("系统版本不支持捕获", "Capture unsupported"),
        WARNING,
      )
    };
    let narrow = window.viewport_size().width < px(980.);

    div()
      .id("console")
      .size_full()
      .overflow_y_scroll()
      .bg(rgb(BACKGROUND))
      .text_color(rgb(TEXT))
      .child(
        div()
          .max_w(px(1440.))
          .mx_auto()
          .p_6()
          .w_full()
          .flex()
          .flex_col()
          .gap_5()
          .child(
            div()
              .flex()
              .justify_between()
              .items_center()
              .gap_3()
              .border_b_1()
              .border_color(rgb(BORDER))
              .pb_5()
              .child(
                div()
                  .child(div().text_2xl().font_semibold().child("SoundTrack"))
                  .child(
                    div()
                      .text_sm()
                      .text_color(rgb(SECONDARY))
                      .child(language.text("应用音频路由台", "App audio mixer")),
                  ),
              )
              .child(
                div()
                  .flex()
                  .items_center()
                  .gap_3()
                  .child(
                    div()
                      .flex()
                      .items_center()
                      .gap_2()
                      .text_sm()
                      .text_color(rgb(status_color))
                      .child(div().size(px(7.)).rounded_full().bg(rgb(status_color)))
                      .child(status),
                  )
                  .child(
                    Button::new("language")
                      .label(language.text("English", "简体中文"))
                      .loading(self.mixer.read(cx).switching_language)
                      .on_click(cx.listener(|this, _, _, cx| {
                        this.mixer.update(cx, |mixer, cx| mixer.toggle_language(cx));
                      })),
                  )
                  .child(
                    Button::new("refresh")
                      .icon(IconName::RefreshCw)
                      .label(language.text("刷新", "Refresh"))
                      .loading(self.refreshing)
                      .on_click(cx.listener(|this, _, _, cx| this.run_action(Action::Refresh, cx))),
                  )
                  .child(
                    Button::new("add")
                      .primary()
                      .icon(IconName::Plus)
                      .label(language.text("添加应用", "Add app"))
                      .on_click(
                        cx.listener(|this, _, window, cx| this.open_add_dialog(window, cx)),
                      ),
                  ),
              ),
          )
          .when_some(self.mixer.read(cx).error.as_ref(), |page, error| {
            page.child(
              notice().child(div().flex_1().child(error.message(language))).child(
                Button::new("dismiss-error")
                  .small()
                  .label(language.text("关闭", "Dismiss"))
                  .on_click(cx.listener(|this, _, _, cx| {
                    this.mixer.update(cx, |mixer, cx| {
                      mixer.error = None;
                      cx.notify();
                    });
                  })),
              ),
            )
          })
          .when_some(self.snapshot.capture_error.as_ref(), |page, error| {
            page.child(notice().child(div().flex_1().child(error.message(language))).when(
              self.snapshot.capture_supported,
              |div| {
                div.child(
                  Button::new("retry")
                    .small()
                    .label(language.text("重试", "Retry"))
                    .loading(self.refreshing)
                    .on_click(cx.listener(|this, _, _, cx| this.run_action(Action::Refresh, cx))),
                )
              },
            ))
          })
          .child(
            div()
              .flex()
              .items_center()
              .justify_between()
              .child(div().text_lg().font_semibold().child(language.text("音频路由", "Audio routes")))
              .child(
                div()
                  .text_sm()
                  .text_color(rgb(SECONDARY))
                  .child(language.app_count(total)),
              ),
          )
          .child(
            div()
              .flex()
              .items_center()
              .gap_4()
              .child(
                div()
                  .flex_1()
                  .child(Input::new(&self.search).cleanable(true)),
              )
              .child(
                gpui_kit::component::switch::Switch::new("filename-fallback")
                  .label(language.text("文件名回退匹配", "Filename fallback"))
                  .tooltip(language.text(
                    "允许匹配其他目录下的同名程序",
                    "Match executables with the same filename in other folders",
                  ))
                  .checked(self.snapshot.file_name_fallback_enabled)
                  .disabled(self.updating_fallback)
                  .on_click(cx.listener(|this, enabled, _, cx| {
                    this.run_action(Action::FileNameFallback(*enabled), cx);
                  })),
              ),
          )
          .child(
            div()
              .flex()
              .when(narrow, |div| div.flex_col())
              .gap_4()
              .children(
                Route::ALL
                  .into_iter()
                  .zip(&routed)
                  .map(|(route, apps)| self.route_panel(route, apps, !query.is_empty(), cx)),
              ),
          )
          .when(!excluded.is_empty(), |page| {
            page.child(
              div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                  div()
                    .text_lg()
                    .font_semibold()
                    .child(format!("{} · {}", language.text("已排除应用", "Excluded apps"), excluded.len())),
                )
                .children(
                  excluded
                    .into_iter()
                    .map(|app| self.application_row(app, cx)),
                ),
            )
          })
          .child(div().text_sm().text_color(rgb(SECONDARY)).child(language.text(
            "在 OBS 中添加 SoundTrack 音源以接收混音。增益和静音只影响送往 OBS 的声音。",
            "Add a SoundTrack source in OBS to receive the mix. Gain and mute affect the audio sent to OBS.",
          ))),
      )
  }
}

fn notice() -> gpui_kit::Div {
  div()
    .flex()
    .items_center()
    .gap_3()
    .rounded_lg()
    .p_3()
    .bg(rgb(0x30271f))
    .text_sm()
    .text_color(rgb(WARNING))
}

fn search_placeholder(language: Language) -> &'static str {
  language.text(
    "搜索应用名、窗口标题或路径",
    "Search by app name, window title, or path",
  )
}

fn matches_search(app: &ApplicationSummary, query: &str, language: Language) -> bool {
  query.is_empty()
    || [
      Some(
        app
          .name
          .as_deref()
          .unwrap_or_else(|| language.unknown_app()),
      ),
      app.file_name.as_deref(),
      app.window_title.as_deref(),
      app.window_class.as_deref(),
      app.executable_path.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|value| value.to_lowercase().contains(query))
}

struct Meter {
  reading: RouteMeter,
  language: Language,
}

impl Render for Meter {
  fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
    let RouteMeter {
      route,
      peak,
      clipping,
    } = self.reading;
    let accent = if clipping {
      WARNING
    } else {
      match route {
        Route::Game => 0x80b7ff,
        Route::Media => 0xbea3ff,
        Route::Voice => 0x68dec1,
      }
    };
    let label = if clipping {
      self.language.text("过载", "Clipping").to_string()
    } else if peak <= 0.00001 {
      "−∞ dB".to_string()
    } else {
      format!("{:.1} dB", 20. * peak.log10())
    };
    div()
      .flex()
      .items_center()
      .gap_3()
      .child(
        div()
          .flex_1()
          .rounded_full()
          .bg(rgb(BORDER))
          .h(px(7.))
          .overflow_hidden()
          .child(
            div()
              .h_full()
              .w(relative(peak.clamp(0., 1.)))
              .bg(rgb(accent)),
          ),
      )
      .child(
        div()
          .w(px(68.))
          .text_right()
          .text_xs()
          .text_color(rgb(accent))
          .child(label),
      )
  }
}
