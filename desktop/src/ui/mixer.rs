use std::thread;
use std::time::Duration;

use async_channel::{Receiver, Sender};
use gpui_kit::{Context, Task};

use crate::language::{ActionError, Language};
use crate::model::{AppSnapshot, Route};
use crate::service::SoundTrackService;

pub enum Action {
  Refresh,
  Move(String, Route),
  Exclude(String, bool),
  Remove(String),
  Add(String, Route),
  FileNameFallback(bool),
  RouteControls(Route, u8, bool),
  ReadSnapshot,
}

impl Action {
  fn run(self, service: &SoundTrackService) -> Reply {
    match self {
      Self::Refresh => Ok(service.refresh_now()?),
      Self::Move(id, route) => service.move_application(&id, route),
      Self::Exclude(id, excluded) => service.set_application_excluded(&id, excluded),
      Self::Remove(id) => Ok(service.remove_application_rule(&id)?),
      Self::Add(path, route) => service.add_offline_application(&path, route),
      Self::FileNameFallback(enabled) => Ok(service.set_file_name_fallback_enabled(enabled)?),
      Self::RouteControls(route, gain, muted) => {
        Ok(service.set_route_controls(route, gain, muted)?)
      }
      Self::ReadSnapshot => Ok(service.snapshot()?),
    }
  }
}

type Reply = Result<AppSnapshot, ActionError>;

enum Request {
  Run(Action, Sender<Reply>),
  SetLanguage(Language, Sender<Result<(), ActionError>>),
}

pub struct Mixer {
  pub service: SoundTrackService,
  requests: Sender<Request>,
  controls: [Controls; 3],
  pub language: Language,
  pub switching_language: bool,
  pub error: Option<ActionError>,
}

#[derive(Default)]
struct Controls {
  gain: u8,
  muted: bool,
  revision: u64,
  debounce: Option<Task<()>>,
}

impl Mixer {
  pub fn new(service: SoundTrackService, language: Language) -> Self {
    let (requests, queue) = async_channel::unbounded::<Request>();
    let worker = service.clone();
    thread::spawn(move || {
      while let Ok(request) = queue.recv_blocking() {
        match request {
          Request::Run(action, reply) => {
            let _ = reply.send_blocking(action.run(&worker));
          }
          Request::SetLanguage(language, reply) => {
            let _ = reply.send_blocking(worker.set_language(language));
          }
        }
      }
    });
    let snapshot = service.snapshot().expect("read initial SoundTrack state");
    let controls = Route::ALL.map(|route| {
      let settings = snapshot
        .routes
        .iter()
        .find(|settings| settings.route == route)
        .unwrap();
      Controls {
        gain: (settings.gain * 100.0).round() as u8,
        muted: settings.muted,
        ..Default::default()
      }
    });
    Self {
      service,
      requests,
      controls,
      language,
      switching_language: false,
      error: None,
    }
  }

  pub fn submit(&self, action: Action) -> Receiver<Reply> {
    let (send, reply) = async_channel::bounded(1);
    self
      .requests
      .try_send(Request::Run(action, send))
      .expect("SoundTrack action worker is running");
    reply
  }

  pub fn toggle_language(&mut self, cx: &mut Context<Self>) {
    if self.switching_language {
      return;
    }
    let language = self.language.other();
    let (send, reply) = async_channel::bounded(1);
    self
      .requests
      .try_send(Request::SetLanguage(language, send))
      .expect("SoundTrack action worker is running");
    self.switching_language = true;
    self.error = None;
    cx.notify();
    cx.spawn(async move |mixer, cx| {
      let result = reply.recv().await;
      let _ = mixer.update(cx, |mixer, cx| {
        mixer.switching_language = false;
        match result {
          Ok(Ok(())) => {
            mixer.language = language;
            language.apply_to_components();
          }
          Ok(Err(error)) => mixer.error = Some(error),
          Err(_) => {}
        }
        cx.notify();
      });
    })
    .detach();
  }

  pub fn controls(&self, route: Route) -> (u8, bool) {
    let controls = &self.controls[route as usize];
    (controls.gain, controls.muted)
  }

  pub fn change_controls(&mut self, route: Route, gain: u8, muted: bool, cx: &mut Context<Self>) {
    let controls = &mut self.controls[route as usize];
    if (controls.gain, controls.muted) == (gain, muted) {
      return;
    }
    controls.gain = gain;
    controls.muted = muted;
    controls.revision += 1;
    let timer = cx.background_executor().timer(Duration::from_millis(140));
    controls.debounce = Some(cx.spawn(async move |mixer, cx| {
      timer.await;
      let _ = mixer.update(cx, |mixer, cx| mixer.commit_controls(route, cx));
    }));
    cx.notify();
  }

  pub fn flush_controls(&mut self, cx: &mut Context<Self>) -> Receiver<Reply> {
    for route in Route::ALL {
      if self.controls[route as usize].debounce.is_some() {
        self.commit_controls(route, cx);
      }
    }
    self.submit(Action::ReadSnapshot)
  }

  fn commit_controls(&mut self, route: Route, cx: &mut Context<Self>) {
    let controls = &mut self.controls[route as usize];
    controls.debounce.take();
    let (gain, muted, revision) = (controls.gain, controls.muted, controls.revision);
    let reply = self.submit(Action::RouteControls(route, gain, muted));
    cx.spawn(async move |mixer, cx| {
      if let Ok(Err(error)) = reply.recv().await {
        let _ = mixer.update(cx, |mixer, cx| {
          eprintln!("{}", error.message(mixer.language));
          let controls = &mut mixer.controls[route as usize];
          if controls.revision == revision
            && let Ok(snapshot) = mixer.service.snapshot()
            && let Some(settings) = snapshot
              .routes
              .iter()
              .find(|settings| settings.route == route)
          {
            controls.gain = (settings.gain * 100.0).round() as u8;
            controls.muted = settings.muted;
          }
          mixer.error = Some(error);
          cx.notify();
        });
      }
    })
    .detach();
  }
}
