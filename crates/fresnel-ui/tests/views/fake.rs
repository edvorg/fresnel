//! The fake core: copies of the state that a test builds, and the commands that the views sent.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use fresnel_core::CoreError;
use fresnel_core::app::{ClusterRow, Command, CoreView, Startup};
use fresnel_core::cluster::{ClusterId, LinkState};
use fresnel_core::kubeconfig::AuthKind;
use fresnel_core::net::credential::{CredentialState, CredentialStatus};
use fresnel_core::net::task::{TaskReport, Tasks};
use fresnel_core::net::{
    ChannelState, ChannelStatus, ClusterStatus, ConnectStatus, ErrorClass, GroupStatus, ThrottleStatus, UpgradeStatus,
};
use fresnel_ui::{Clock, Shell};
use tokio::runtime::{Builder, Runtime};

pub(crate) use crate::edges::{
    JOB_WIDENING, assert_dragged, dock_edge, drag_chosen, grow_dock, move_edge, put_dock_edge, widen_job, widen_panel,
};
pub(crate) use crate::journal::{journal, journal_of};

pub(crate) const SECOND: Duration = Duration::from_secs(1);
/// The longest wait for a frame that must come.
const LIMIT: Duration = Duration::from_secs(30);
/// The most frames in sequence that ask for one more frame at once.
const MOST_FRAMES: u64 = 32;

/// The time of each view test: 2027-01-15 08:00:00 UTC.
pub(crate) fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + 1_800_000_000 * SECOND
}

/// What stands in for the core: the copy that the next frame reads, each command that a
/// frame gave back, and the task start function with the report of each task that ended.
pub(crate) struct FakeCore {
    pub(crate) view: CoreView,
    pub(crate) sent: Vec<Command>,
    /// The milliseconds of the clock of the views after `now`: a test moves the time with
    /// no change of the state.
    later: Arc<AtomicU64>,
    shell: Option<Shell>,
    tasks: Tasks,
    reports: Arc<Mutex<Vec<String>>>,
    /// A worker thread needs no runtime, but the task start function takes the handle of one.
    _runtime: Runtime,
}

impl FakeCore {
    fn new(view: CoreView) -> Self {
        let runtime = Builder::new_current_thread().build().expect("a runtime");
        let reports = Arc::new(Mutex::new(Vec::new()));
        let tasks = Tasks::new(runtime.handle().clone(), {
            let reports = Arc::clone(&reports);
            move |report: TaskReport| reports.lock().expect("a lock").push(report.to_string())
        });
        Self { view, sent: Vec::new(), later: Arc::default(), shell: None, tasks, reports, _runtime: runtime }
    }

    /// Moves the clock of the views to `later` after `now`.
    pub(crate) fn move_clock(&self, later: Duration) {
        self.later.store(u64::try_from(later.as_millis()).expect("a short time"), Ordering::Relaxed);
    }
}

impl Drop for FakeCore {
    /// A worker thread of the views that ends is a defect, and it fails the test.
    fn drop(&mut self) {
        if !std::thread::panicking() {
            assert_eq!(*self.reports.lock().expect("a lock"), Vec::<String>::new(), "a task of the views ended");
        }
    }
}

pub(crate) type Window = Harness<'static, FakeCore>;

/// The size of the window of a test. The table of a page has the width that it had next to
/// the sidebar of milestone M1 in a window of 1280 points, so the drags of the tests of
/// the column edges keep their places.
pub(crate) const WINDOW: egui::Vec2 = egui::vec2(1328.0, 800.0);

/// The window of the app with no window, in the dark theme.
pub(crate) fn window(view: CoreView) -> Window {
    window_with(view, egui::Theme::Dark, 1.0)
}

pub(crate) fn window_with(view: CoreView, theme: egui::Theme, pixels_per_point: f32) -> Window {
    build(view, theme, pixels_per_point, true)
}

/// The window with no GPU code, for a test that measures the time of its frames. Such a
/// window cannot give a picture.
pub(crate) fn window_with_no_gpu(view: CoreView, pixels_per_point: f32) -> Window {
    build(view, egui::Theme::Dark, pixels_per_point, false)
}

fn build(view: CoreView, theme: egui::Theme, pixels_per_point: f32, gpu: bool) -> Window {
    let frame = |ui: &mut egui::Ui, core: &mut FakeCore| {
        let shell = core.shell.get_or_insert_with(|| {
            let later = Arc::clone(&core.later);
            let clock = Clock::reading(move || now() + Duration::from_millis(later.load(Ordering::Relaxed)));
            Shell::new(ui.ctx(), clock, &core.tasks)
        });
        // The logic and then the frame, as eframe runs a window that shows.
        shell.logic(ui.ctx(), || core.view.clone());
        let commands = shell.show(ui, &core.view);
        core.sent.extend(commands);
    };
    let builder = Harness::builder()
        .with_size(WINDOW)
        .with_pixels_per_point(pixels_per_point)
        .with_theme(theme)
        // A worker thread asks for a frame when its rows are there, at any moment. Some
        // frames in sequence are thus no fault; a view that asks with no end still is one.
        .with_max_steps(MOST_FRAMES)
        // The frame time of a display. With the longer one of the harness, a repaint that
        // a view asks for after 200 ms would count as a frame that follows at once.
        .with_step_dt(1.0 / 60.0);
    let builder = if gpu { builder.wgpu() } else { builder };
    let mut window = builder.build_ui_state(frame, FakeCore::new(view));
    // The worker thread of the Pod table gives its first rows, also for no pod. The
    // count of the rows shows from then on: "25 pods", or "2 of 25 pods".
    until(&mut window, "the first rows of the Pod table", |window| {
        let is_count = |node: &egui_kittest::Node<'_>| {
            let text = node.value().unwrap_or_default();
            text.starts_with(|first: char| first.is_ascii_digit())
                && (text.ends_with(" pods") || text.ends_with(" pod"))
        };
        window.query_all_by_role(egui::accesskit::Role::Label).any(|node| is_count(&node))
    });
    window
}

/// One pass of the logic of the shell with no frame, as eframe runs a hidden window
/// (`App::logic`) with the window state of `input`. Gives the commands to the window.
pub(crate) fn logic(window: &mut Window, input: &egui::RawInput) -> Vec<egui::ViewportCommand> {
    let ctx = window.ctx.clone();
    let FakeCore { shell, view, .. } = window.state_mut();
    let shell = shell.as_mut().expect("the shell of the first frame");
    let output = ctx.run_logic(input, |ctx| shell.logic(ctx, || view.clone()));
    output.viewport_commands.get(&egui::ViewportId::ROOT).cloned().unwrap_or_default()
}

/// A quit of the app outside a frame, as the program gives the shell the quit that the system
/// asks for: the Quit item and the Dock of macOS. Gives the decision.
pub(crate) fn quit_app(window: &Window) -> fresnel_ui::Quit {
    let FakeCore { shell, view, .. } = window.state();
    let question = shell.as_ref().expect("the shell of the first frame").quit_question();
    question.decide(&window.ctx, || view.clone())
}

/// Draws frames until the window meets the condition, as a window does that a worker
/// thread or the core wakes. The wait ends with the condition, not after a fixed time.
pub(crate) fn until(window: &mut Window, what: &str, met: impl Fn(&Window) -> bool) {
    let started = Instant::now();
    loop {
        window.run();
        if met(window) {
            return;
        }
        assert!(started.elapsed() < LIMIT, "in time: {what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The window with the Connections view in its center.
pub(crate) fn connections_window(view: CoreView) -> Window {
    let mut window = window(view);
    open_page(&mut window, "Connections");
    window
}

/// Opens a page of the sidebar. The dock has a tab with the name of a page, so the role
/// tells the two. The sidebar scrolls to the entry first: a click needs it on the screen.
pub(crate) fn open_page(window: &mut Window, page: &str) {
    window.get_by_role_and_label(egui::accesskit::Role::RadioButton, page).scroll_to_me();
    window.run();
    window.get_by_role_and_label(egui::accesskit::Role::RadioButton, page).click();
    window.run();
}

/// Opens a tab of the dock.
pub(crate) fn open_tab(window: &mut Window, tab: &str) {
    window.get_by_role_and_label(egui::accesskit::Role::Button, tab).click();
    window.run();
}

/// True when each label with this text shows it whole, and one does. A label that cuts its
/// text is as wide as the part that it shows, with "…".
pub(crate) fn whole(window: &Window, text: &str) -> bool {
    let font = egui::TextStyle::Body.resolve(&window.ctx.global_style());
    let galley = window.ctx.fonts_mut(|fonts| fonts.layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE));
    let mut labels = window.query_all_by_label(text).peekable();
    labels.peek().is_some() && labels.all(|label| label.rect().width() >= galley.size().x - 0.5)
}

/// Gives these events to one frame, as a slow frame gets each key that the user pressed
/// since the frame before. The harness gives each queued event a frame of its own.
pub(crate) fn in_one_frame(window: &mut Window, events: impl IntoIterator<Item = egui::Event>) {
    window.input_mut().events.extend(events);
    window.step();
}

/// The events of a press of a key with these modifiers.
pub(crate) fn press(modifiers: egui::Modifiers, key: egui::Key) -> [egui::Event; 2] {
    let event = |pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers };
    [event(true), event(false)]
}

/// True when the frame shows this text one time or more.
pub(crate) fn shows(window: &Window, text: &str) -> bool {
    window.query_all_by_label(text).next().is_some()
}

/// The texts of a list that the frame does not show.
pub(crate) fn absent<'a>(window: &Window, texts: &[&'a str]) -> Vec<&'a str> {
    texts.iter().copied().filter(|text| !shows(window, text)).collect()
}

/// A live channel with the values of a healthy connection.
pub(crate) fn channel(state: ChannelState) -> ChannelStatus {
    ChannelStatus {
        state,
        since: now() - 60 * SECOND,
        streams_open: 0,
        stream_budget: 70,
        server_stream_limit: Some(100),
        ping_time: Some(Duration::from_millis(12)),
        last_frame_age: Some(3 * SECOND),
        connect_attempts: 1,
        connections: 1,
        last_error: None,
    }
}

/// A channel that never got an answer.
pub(crate) fn new_channel(state: ChannelState) -> ChannelStatus {
    ChannelStatus { ping_time: None, last_frame_age: None, connections: 0, ..channel(state) }
}

pub(crate) fn group(channels: Vec<ChannelStatus>) -> GroupStatus {
    GroupStatus { channels, waiting: 0 }
}

/// The status of a cluster with these channels for watches, requests and log streams.
pub(crate) fn status(channels: [ChannelStatus; 3], credential: Option<CredentialState>) -> ClusterStatus {
    let [watches, requests, logs] = channels.map(|channel| group(vec![channel]));
    ClusterStatus {
        name: "fake".to_owned(),
        connect: ConnectStatus {
            addresses: Vec::new(),
            resolve_error: None,
            connect_time: Some(Duration::from_millis(40)),
            hedge_delay: Duration::from_millis(150),
            connects: 3,
            attempts: 3,
        },
        outage: None,
        watches,
        requests,
        logs,
        credential: credential.map(|state| CredentialStatus { state, plugin_runs: 1, unauthorized: 0, proofs: 0 }),
        upgrade: UpgradeStatus::default(),
        throttle: ThrottleStatus::default(),
    }
}

/// One live channel for each purpose.
pub(crate) fn live_channels() -> [ChannelStatus; 3] {
    [(); 3].map(|()| channel(ChannelState::Live))
}

/// A token that is valid for one more hour.
pub(crate) fn valid() -> CredentialState {
    CredentialState::Valid { until: Some(now() + 3600 * SECOND) }
}

/// A live cluster with a valid token.
pub(crate) fn live_status() -> ClusterStatus {
    status(live_channels(), Some(valid()))
}

/// A selected cluster with a plugin and this state of its connections.
pub(crate) fn row(name: &str, link: LinkState) -> ClusterRow {
    ClusterRow {
        id: ClusterId::new(name),
        server: Ok(format!("{name}.k8s.example:443")),
        auth: Some(AuthKind::Plugin("doctl".to_owned())),
        selected: true,
        link,
        data: None,
    }
}

pub(crate) fn connected(name: &str, status: ClusterStatus) -> ClusterRow {
    row(name, LinkState::On(Box::new(status)))
}

/// Gives a cluster the data of its stores.
pub(crate) trait WithData {
    fn with(self, data: Option<fresnel_core::app::ClusterData>) -> Self;
}

impl WithData for ClusterRow {
    fn with(self, data: Option<fresnel_core::app::ClusterData>) -> Self {
        Self { data, ..self }
    }
}

/// A cluster that is not selected.
pub(crate) fn off(name: &str) -> ClusterRow {
    ClusterRow { selected: false, ..row(name, LinkState::Off) }
}

pub(crate) fn error(text: &str) -> CoreError {
    CoreError::new(ErrorClass::Invalid, text)
}

/// The view of a core whose start is complete, with no saved table layout and an empty journal.
pub(crate) fn view(clusters: Vec<ClusterRow>) -> CoreView {
    let (tables, journal, jobs) = (Some(Arc::default()), Arc::default(), Arc::default());
    let (config, config_file, terminals) = (Arc::default(), Arc::default(), Arc::default());
    let (startup, shell_problem, manifest, create, edits) = (Startup::Ready, None, None, None, Vec::new());
    let forwards = Arc::from([]);
    CoreView {
        startup,
        shell_problem,
        clusters,
        tables,
        config,
        config_file,
        manifest,
        edits,
        create,
        jobs,
        terminals,
        forwards,
        journal,
    }
}
