use std::collections::HashSet;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::{ListState, TableState};

use crate::slurm::{
    Job, JobType, Node, Partition, SlurmClient, SubmitConfig,
};

// ─── Tabs ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Tab {
    Dashboard,
    Jobs,
    Submit,
    Cluster,
    Users,
}

impl Tab {
    pub fn index(&self) -> usize {
        match self {
            Tab::Dashboard => 0,
            Tab::Jobs      => 1,
            Tab::Submit    => 2,
            Tab::Cluster   => 3,
            Tab::Users     => 4,
        }
    }
    pub fn from_index(i: usize) -> Self {
        match i {
            0 => Tab::Dashboard,
            1 => Tab::Jobs,
            2 => Tab::Submit,
            3 => Tab::Cluster,
            4 => Tab::Users,
            _ => Tab::Dashboard,
        }
    }
    pub fn titles() -> Vec<&'static str> {
        vec![
            "(1) Dashboard",
            "(2) My Jobs",
            "(3) Submit",
            "(4) Cluster",
            "(5) Users",
        ]
    }
}

// ─── Submit wizard state ──────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum SubmitStep {
    JobType,
    Details,
    Resources,
    Script,
    Review,
}

pub struct SubmitState {
    pub step: SubmitStep,
    pub config: SubmitConfig,
    pub focused_field: usize,
    pub result: Option<String>,
    pub error: Option<String>,
}

impl Default for SubmitState {
    fn default() -> Self {
        Self {
            step: SubmitStep::JobType,
            config: SubmitConfig::default(),
            focused_field: 0,
            result: None,
            error: None,
        }
    }
}

impl SubmitState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn field_count(&self) -> usize {
        match self.step {
            SubmitStep::JobType => 2,
            SubmitStep::Details => 4,
            SubmitStep::Resources => 7,
            SubmitStep::Script => 3,
            SubmitStep::Review => 2,
        }
    }
}

// ─── Per-tab state ────────────────────────────────────────────────────────────

pub struct JobsState {
    pub table_state: TableState,
    pub show_details: bool,
    /// Job IDs currently marked for batch action
    pub selected_jobs: HashSet<String>,
    /// Username being searched right now (search box is open)
    pub search_mode: bool,
    /// Text typed in the search box
    pub search_input: String,
    /// Currently applied user filter (empty = own jobs)
    pub user_filter: String,
}

impl Default for JobsState {
    fn default() -> Self {
        Self {
            table_state: TableState::default(),
            show_details: false,
            selected_jobs: HashSet::new(),
            search_mode: false,
            search_input: String::new(),
            user_filter: String::new(),
        }
    }
}

pub struct ClusterState {
    pub partition_list: ListState,
    pub node_table: TableState,
    pub selected_partition: Option<String>,
}

impl Default for ClusterState {
    fn default() -> Self {
        Self {
            partition_list: ListState::default(),
            node_table: TableState::default(),
            selected_partition: None,
        }
    }
}

// ─── Users tab state ──────────────────────────────────────────────────────────

pub struct UsersState {
    /// Text currently in the search box (being typed)
    pub input: String,
    /// The username that was last searched
    pub searched_user: String,
    /// Jobs returned for that user
    pub jobs: Vec<crate::slurm::Job>,
    /// Error from the last fetch, if any
    pub error: Option<String>,
    /// Whether the search box is focused (capturing keyboard input)
    pub search_focused: bool,
    pub table_state: TableState,
    pub show_details: bool,
}

impl Default for UsersState {
    fn default() -> Self {
        Self {
            input: String::new(),
            searched_user: String::new(),
            jobs: Vec::new(),
            error: None,
            search_focused: true, // search box focused by default when tab opens
            table_state: TableState::default(),
            show_details: false,
        }
    }
}

// ─── Per-source refresh schedule ─────────────────────────────────────────────

/// Tracks the last time each Slurm data source was successfully queried.
/// Each source has its own minimum interval so we never hammer the scheduler.
pub struct RefreshSchedule {
    /// squeue — follows user's --refresh setting (floor: 10 s)
    pub jobs_last:     Instant,
    pub jobs_interval: Duration,
    /// sinfo — cluster topology changes slowly (floor: 60 s)
    pub cluster_last:  Instant,
}

pub const CLUSTER_MIN_SECS: u64 = 30;

impl RefreshSchedule {
    pub fn new(user_secs: u64) -> Self {
        // Minimum 1 s for squeue (slurmctld only, no DB).
        // Cluster (sinfo) has its own separate floor via CLUSTER_MIN_SECS.
        let jobs_interval = Duration::from_secs(user_secs.max(1));
        let far_past = Instant::now() - Duration::from_secs(9999);
        Self {
            jobs_last:     far_past,
            jobs_interval,
            cluster_last:  far_past,
        }
    }

    pub fn jobs_due(&self) -> bool {
        self.jobs_last.elapsed() >= self.jobs_interval
    }
    pub fn cluster_due(&self) -> bool {
        self.cluster_last.elapsed() >= Duration::from_secs(CLUSTER_MIN_SECS)
    }
}

#[derive(Debug, Clone)]
pub enum PopupKind {
    Confirm { title: String, message: String, job_ids: Vec<String>, action: JobAction },
    Info { title: String, message: String },
}

#[derive(Debug, Clone)]
pub enum JobAction {
    Cancel,
    Hold,
    Release,
}

// ─── App ──────────────────────────────────────────────────────────────────────

pub struct App {
    pub tab: Tab,
    pub should_quit: bool,
    pub show_help: bool,
    pub popup: Option<PopupKind>,

    // Shared Slurm data
    pub my_jobs: Vec<Job>,
    pub partitions: Vec<Partition>,
    pub nodes: Vec<Node>,

    // Per-tab state
    pub jobs_state: JobsState,
    pub submit_state: SubmitState,
    pub cluster_state: ClusterState,
    pub users_state: UsersState,

    // Status bar
    pub status: String,
    pub loading: bool,
    pub last_refresh: Instant,
    pub refresh_secs: u64,
    pub schedule: RefreshSchedule,

    pub client: SlurmClient,
}

impl App {
    pub fn new(mock: bool, refresh_secs: u64) -> Self {
        Self {
            tab: Tab::Dashboard,
            should_quit: false,
            show_help: false,
            popup: None,
            my_jobs: Vec::new(),
            partitions: Vec::new(),
            nodes: Vec::new(),
            jobs_state: JobsState::default(),
            submit_state: SubmitState::default(),
            cluster_state: ClusterState::default(),
            users_state: UsersState::default(),
            status: "Initialising…".to_string(),
            loading: true,
            last_refresh: Instant::now(),
            refresh_secs,
            schedule: RefreshSchedule::new(refresh_secs),
            client: SlurmClient::new(mock),
        }
    }

    // ── Data refresh ──────────────────────────────────────────────────────────

    /// Called on every tick. Only queries sources whose interval has elapsed.
    /// sacct is NEVER called here — only on explicit user request.
    pub async fn tick_refresh(&mut self) {
        let mut refreshed_any = false;

        if self.schedule.jobs_due() {
            self.fetch_jobs().await;
            self.schedule.jobs_last = Instant::now();
            refreshed_any = true;
        }

        if self.schedule.cluster_due() {
            self.fetch_cluster().await;
            self.schedule.cluster_last = Instant::now();
            refreshed_any = true;
        }

        if refreshed_any {
            self.last_refresh = Instant::now();
            self.update_status();
        }
    }

    /// Called on explicit 'r' — refreshes jobs + cluster immediately.
    /// sacct is NOT included: it is slow, hits the accounting DB, and is
    /// only needed when the user is actively viewing the History tab.
    /// To refresh history, press 'r' or 'd' while on the History tab.
    pub async fn force_refresh(&mut self) {
        self.loading = true;
        self.status = "Refreshing…".to_string();

        self.fetch_jobs().await;
        self.schedule.jobs_last = Instant::now();

        self.fetch_cluster().await;
        self.schedule.cluster_last = Instant::now();

        self.last_refresh = Instant::now();
        self.loading = false;
        self.update_status();
    }

    /// Initial load on startup — fetches jobs and cluster only.
    /// sacct is intentionally skipped: it can be slow and would block the
    /// first frame from rendering. History loads on the first explicit 'r'.
    pub async fn initial_load(&mut self) {
        self.loading = true;
        self.status = "Loading…".to_string();

        self.fetch_jobs().await;
        self.schedule.jobs_last = Instant::now();

        self.fetch_cluster().await;
        self.schedule.cluster_last = Instant::now();

        self.last_refresh = Instant::now();
        self.loading = false;
        self.update_status();
    }

    async fn fetch_jobs(&mut self) {
        let result = if self.jobs_state.user_filter.is_empty() {
            self.client.get_my_jobs().await
        } else {
            self.client.get_jobs_for_user(&self.jobs_state.user_filter.clone()).await
        };
        match result {
            Ok(jobs) => self.my_jobs = jobs,
            Err(e)   => self.status = format!("squeue error: {e}"),
        }
    }

    async fn fetch_cluster(&mut self) {
        match self.client.get_partitions().await {
            Ok(p) => self.partitions = p,
            Err(e) => self.status = format!("sinfo error: {e}"),
        }
        match self.client.get_nodes().await {
            Ok(n) => self.nodes = n,
            Err(e) => {
                // Non-fatal: cluster tab degrades gracefully without per-node data
                // but the user should know why it's empty.
                if !self.status.contains("error") {
                    self.status = format!("sinfo -N warning: {e}");
                }
            }
        }
    }

    fn update_status(&mut self) {
        if !self.status.contains("error") {
            let active = self.my_jobs.iter().filter(|j| j.state.is_active()).count();
            self.status = format!("{} active jobs", active);
        }
    }

    pub async fn on_tick(&mut self) {
        self.tick_refresh().await;
    }

    // ── Available partitions helper ───────────────────────────────────────────

    pub fn partition_names(&self) -> Vec<String> {
        self.partitions.iter().map(|p| p.name.clone()).collect()
    }

    // ── Visible jobs for cluster tab node filter ──────────────────────────────

    pub fn visible_nodes(&self) -> Vec<&Node> {
        match &self.cluster_state.selected_partition {
            None => self.nodes.iter().collect(),
            Some(p) => self.nodes.iter().filter(|n| n.partitions.contains(p)).collect(),
        }
    }

    // ── Global key handler — returns true if app should quit ─────────────────

    pub async fn handle_key(&mut self, key: KeyEvent) -> bool {
        // Ctrl-C always quits
        if key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('c') {
            return true;
        }

        // Dismiss popup first
        if self.popup.is_some() {
            return self.handle_popup_key(key).await;
        }

        // When the Users tab search box is focused, text input goes there.
        // BUT global shortcuts (q, 1-6, Tab, Ctrl-C) must still work — only
        // swallow printable chars and editing keys that are not already handled above.
        if self.tab == Tab::Users && self.users_state.search_focused {
            match key.code {
                // Let global tab-switching and quit keys fall through
                KeyCode::Char('1'..='5') | KeyCode::Tab | KeyCode::BackTab => {}
                // Everything else is consumed by the search box
                _ => {
                    self.handle_users_key(key).await;
                    return false;
                }
            }
        }

        // Help overlay toggle
        if key.code == KeyCode::Char('?') {
            self.show_help = !self.show_help;
            return false;
        }
        if self.show_help {
            self.show_help = false;
            return false;
        }

        // Tab switching by number
        match key.code {
            KeyCode::Char('1') => { self.tab = Tab::Dashboard; return false; }
            KeyCode::Char('2') => { self.tab = Tab::Jobs; return false; }
            KeyCode::Char('3') => { self.tab = Tab::Submit; return false; }
            KeyCode::Char('4') => { self.tab = Tab::Cluster; return false; }
            KeyCode::Char('5') => {
                self.tab = Tab::Users;
                self.users_state.search_focused = true;
                return false;
            }
            KeyCode::Tab => {
                let next = (self.tab.index() + 1) % 5;
                self.tab = Tab::from_index(next);
                return false;
            }
            KeyCode::BackTab => {
                let prev = (self.tab.index() + 4) % 5;
                self.tab = Tab::from_index(prev);
                return false;
            }
            KeyCode::Char('q') | KeyCode::Char('Q') => return true,
            KeyCode::Char('r') | KeyCode::Char('R') => {
                if self.tab != Tab::Submit {
                    self.force_refresh().await;
                    return false;
                }
            }
            _ => {}
        }

        // Delegate to active tab — Users tab when search is focused was already
        // handled above, so skip it here to avoid double-processing.
        if !(self.tab == Tab::Users && self.users_state.search_focused) {
            match self.tab {
                Tab::Dashboard  => self.handle_dashboard_key(key).await,
                Tab::Jobs       => self.handle_jobs_key(key).await,
                Tab::Submit     => self.handle_submit_key(key).await,
                Tab::Cluster    => self.handle_cluster_key(key),
                Tab::Users      => self.handle_users_key(key).await,
            }
        }
        false
    }

    // ── Popup key handler ─────────────────────────────────────────────────────

    async fn handle_popup_key(&mut self, key: KeyEvent) -> bool {
        let popup = match self.popup.take() {
            Some(p) => p,
            None => return false,
        };
        match &popup {
            PopupKind::Confirm { job_ids, action, .. } => {
                match key.code {
                    KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                        let ids: Vec<String> = job_ids.clone();
                        let mut errors = Vec::new();
                        for id in &ids {
                            let res = match action {
                                JobAction::Cancel  => self.client.cancel_job(id).await,
                                JobAction::Hold    => self.client.hold_job(id).await,
                                JobAction::Release => self.client.release_job(id).await,
                            };
                            if let Err(e) = res {
                                errors.push(format!("{id}: {e}"));
                            }
                        }
                        self.jobs_state.selected_jobs.clear();
                        // Lightweight refresh: only re-fetch the job list, not accounting
                        self.fetch_jobs().await;
                        self.schedule.jobs_last = Instant::now();
                        self.update_status();
                        if !errors.is_empty() {
                            self.status = format!("Errors: {}", errors.join("; "));
                        }
                    }
                    _ => { /* any other key — drop popup, no action */ }
                }
            }
            PopupKind::Info { .. } => {
                self.popup = None;
            }
        }
        false
    }

    // ── Dashboard key handler ─────────────────────────────────────────────────

    async fn handle_dashboard_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => { self.tab = Tab::Jobs; }
            KeyCode::Char('s') | KeyCode::Char('S') => { self.tab = Tab::Submit; }
            _ => {}
        }
    }

    // ── Jobs tab key handler ──────────────────────────────────────────────────

    async fn handle_jobs_key(&mut self, key: KeyEvent) {
        let len = self.my_jobs.len();
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                let i = self.jobs_state.table_state.selected()
                    .map(|i| (i + 1).min(len.saturating_sub(1))).unwrap_or(0);
                self.jobs_state.table_state.select(Some(i));
            }
            KeyCode::Up | KeyCode::Char('k') => {
                let i = self.jobs_state.table_state.selected()
                    .map(|i| i.saturating_sub(1)).unwrap_or(0);
                self.jobs_state.table_state.select(Some(i));
            }
            // Esc when no search box: clear the user filter and go back to own jobs
            KeyCode::Esc => {
                if !self.jobs_state.user_filter.is_empty() {
                    self.jobs_state.user_filter.clear();
                    self.jobs_state.table_state.select(None);
                    self.force_refresh().await;
                }
            }
            // Space: toggle current row in/out of the selection set
            KeyCode::Char(' ') => {
                if let Some(idx) = self.jobs_state.table_state.selected() {
                    if let Some(job) = self.my_jobs.get(idx) {
                        let id = job.id.clone();
                        if self.jobs_state.selected_jobs.contains(&id) {
                            self.jobs_state.selected_jobs.remove(&id);
                        } else {
                            self.jobs_state.selected_jobs.insert(id);
                        }
                    }
                }
            }
            // a: select all active jobs / clear if all already selected
            KeyCode::Char('a') | KeyCode::Char('A') => {
                let active_ids: Vec<String> = self.my_jobs.iter()
                    .filter(|j| j.state.is_active())
                    .map(|j| j.id.clone())
                    .collect();
                let all_selected = active_ids.iter()
                    .all(|id| self.jobs_state.selected_jobs.contains(id));
                if all_selected {
                    self.jobs_state.selected_jobs.clear();
                } else {
                    for id in active_ids { self.jobs_state.selected_jobs.insert(id); }
                }
            }
            KeyCode::Enter => {
                if len > 0 && self.jobs_state.table_state.selected().is_some() {
                    self.jobs_state.show_details = !self.jobs_state.show_details;
                }
            }
            KeyCode::Char('c') | KeyCode::Char('C') => {
                self.prompt_job_action(JobAction::Cancel).await;
            }
            KeyCode::Char('h') | KeyCode::Char('H') => {
                self.prompt_job_action(JobAction::Hold).await;
            }
            KeyCode::Char('l') | KeyCode::Char('L') => {
                self.prompt_job_action(JobAction::Release).await;
            }
            KeyCode::Char('s') | KeyCode::Char('S') => { self.tab = Tab::Submit; }
            _ => {}
        }
    }

    /// Build a confirmation popup for either the multi-selection or the cursor row.
    async fn prompt_job_action(&mut self, action: JobAction) {
        // Determine which job IDs to act on
        let job_ids: Vec<String> = if !self.jobs_state.selected_jobs.is_empty() {
            // Filter to only jobs that are valid for this action
            self.my_jobs.iter()
                .filter(|j| {
                    self.jobs_state.selected_jobs.contains(&j.id) && match action {
                        JobAction::Cancel => j.state.is_active(),
                        JobAction::Hold   => j.state.is_active(),
                        JobAction::Release => true,
                    }
                })
                .map(|j| j.id.clone())
                .collect()
        } else {
            // Single-row mode
            match self.jobs_state.table_state.selected()
                .and_then(|i| self.my_jobs.get(i))
            {
                Some(job) => {
                    let ok = match action {
                        JobAction::Cancel | JobAction::Hold => job.state.is_active(),
                        JobAction::Release => true,
                    };
                    if ok { vec![job.id.clone()] } else { return; }
                }
                None => return,
            }
        };

        if job_ids.is_empty() { return; }

        let count = job_ids.len();
        let verb = match action {
            JobAction::Cancel  => "cancel",
            JobAction::Hold    => "hold",
            JobAction::Release => "release",
        };
        let (title, message) = if count == 1 {
            let name = self.my_jobs.iter()
                .find(|j| j.id == job_ids[0])
                .map(|j| j.name.as_str()).unwrap_or("");
            let title = format!("{}  {} Job", if matches!(action, JobAction::Cancel) { "⚠ " } else { "" }, verb.to_uppercase());
            let msg = if matches!(action, JobAction::Cancel) {
                format!("This will permanently cancel job {} \"{}\".\n  Any running work will be lost. Are you sure?", job_ids[0], name)
            } else {
                format!("{} job {} \"{}\"?", verb.to_uppercase(), job_ids[0], name)
            };
            (title, msg)
        } else {
            let id_list = job_ids.iter().take(8)
                .cloned().collect::<Vec<_>>().join(", ");
            let ellipsis = if count > 8 { format!(" … and {} more", count - 8) } else { String::new() };
            let title = format!("{}  {} {} Jobs",
                if matches!(action, JobAction::Cancel) { "⚠ " } else { "" },
                verb.to_uppercase(), count);
            let msg = if matches!(action, JobAction::Cancel) {
                format!("This will permanently cancel {} jobs.\n  IDs: {}{}\n  Any running work will be lost. Are you sure?", count, id_list, ellipsis)
            } else {
                format!("{} {} jobs?\n  IDs: {}{}", verb.to_uppercase(), count, id_list, ellipsis)
            };
            (title, msg)
        };

        self.popup = Some(PopupKind::Confirm { title, message, job_ids, action });
    }

    // ── Submit wizard key handler ─────────────────────────────────────────────

    async fn handle_submit_key(&mut self, key: KeyEvent) {
        let step = self.submit_state.step.clone();
        match step {
            SubmitStep::JobType => match key.code {
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                    self.submit_state.focused_field = (self.submit_state.focused_field + 1) % 2;
                }
                KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => {
                    self.submit_state.focused_field = (self.submit_state.focused_field + 1) % 2;
                }
                KeyCode::Enter | KeyCode::Char(' ') => {
                    self.submit_state.config.job_type = if self.submit_state.focused_field == 0 {
                        JobType::Batch
                    } else {
                        JobType::Interactive
                    };
                    // Pre-fill default partition
                    if self.submit_state.config.partition.is_empty() {
                        if let Some(p) = self.partitions.iter().find(|p| p.is_default) {
                            self.submit_state.config.partition = p.name.clone();
                        } else if let Some(p) = self.partitions.first() {
                            self.submit_state.config.partition = p.name.clone();
                        }
                    }
                    self.submit_state.step = SubmitStep::Details;
                    self.submit_state.focused_field = 0;
                }
                KeyCode::Esc => { self.submit_state.reset(); self.tab = Tab::Dashboard; }
                _ => {}
            },

            SubmitStep::Details => self.handle_text_step(key, 4).await,
            SubmitStep::Resources => self.handle_text_step(key, 7).await,
            SubmitStep::Script => self.handle_text_step(key, 3).await,

            SubmitStep::Review => match key.code {
                KeyCode::Enter | KeyCode::Char('s') | KeyCode::Char('S') => {
                    // Submit
                    let config = self.submit_state.config.clone();
                    match self.client.submit_batch(&config).await {
                        Ok(msg) => {
                            self.submit_state.result = Some(msg.clone());
                            self.popup = Some(PopupKind::Info {
                                title: "Submitted!".to_string(),
                                message: msg,
                            });
                            self.submit_state.reset();
                            self.force_refresh().await;
                            self.tab = Tab::Jobs;
                        }
                        Err(e) => {
                            self.submit_state.error = Some(format!("{e}"));
                        }
                    }
                }
                KeyCode::Esc | KeyCode::Char('b') => {
                    self.submit_state.step = SubmitStep::Script;
                    self.submit_state.focused_field = 0;
                }
                _ => {}
            },
        }
    }

    /// Generic text-field navigation and editing for a wizard step.
    async fn handle_text_step(&mut self, key: KeyEvent, field_count: usize) {
        let next_step = match self.submit_state.step {
            SubmitStep::Details => SubmitStep::Resources,
            SubmitStep::Resources => SubmitStep::Script,
            SubmitStep::Script => SubmitStep::Review,
            _ => return,
        };
        let prev_step = match self.submit_state.step {
            SubmitStep::Details => SubmitStep::JobType,
            SubmitStep::Resources => SubmitStep::Details,
            SubmitStep::Script => SubmitStep::Resources,
            _ => return,
        };

        match key.code {
            KeyCode::Tab | KeyCode::Down => {
                self.submit_state.focused_field =
                    (self.submit_state.focused_field + 1) % field_count;
            }
            KeyCode::BackTab | KeyCode::Up => {
                self.submit_state.focused_field =
                    (self.submit_state.focused_field + field_count - 1) % field_count;
            }
            KeyCode::Enter => {
                if self.submit_state.focused_field == field_count - 1 {
                    self.submit_state.step = next_step;
                    self.submit_state.focused_field = 0;
                } else {
                    self.submit_state.focused_field =
                        (self.submit_state.focused_field + 1) % field_count;
                }
            }
            KeyCode::Esc => {
                self.submit_state.step = prev_step;
                self.submit_state.focused_field = 0;
            }
            KeyCode::Backspace => {
                self.edit_focused_field(|s| { s.pop(); });
            }
            KeyCode::Char(c) => {
                let ch = c;
                self.edit_focused_field(move |s| s.push(ch));
            }
            _ => {}
        }
    }

    /// Route a character edit to the currently focused field in the current step.
    fn edit_focused_field(&mut self, f: impl Fn(&mut String)) {
        let field = self.submit_state.focused_field;
        match self.submit_state.step {
            SubmitStep::Details => match field {
                0 => f(&mut self.submit_state.config.job_name),
                1 => f(&mut self.submit_state.config.partition),
                2 => f(&mut self.submit_state.config.qos),
                3 => f(&mut self.submit_state.config.account),
                _ => {}
            },
            SubmitStep::Resources => match field {
                0 => f(&mut self.submit_state.config.num_nodes),
                1 => f(&mut self.submit_state.config.cpus_per_task),
                2 => f(&mut self.submit_state.config.tasks_per_node),
                3 => f(&mut self.submit_state.config.memory),
                4 => f(&mut self.submit_state.config.time_limit),
                5 => f(&mut self.submit_state.config.gpus),
                6 => f(&mut self.submit_state.config.gpu_type),
                _ => {}
            },
            SubmitStep::Script => match field {
                0 => {} // radio — handled elsewhere
                1 => f(&mut self.submit_state.config.script_path),
                2 => f(&mut self.submit_state.config.command),
                _ => {}
            },
            _ => {}
        }
    }

    // ── Cluster tab key handler ───────────────────────────────────────────────

    fn handle_cluster_key(&mut self, key: KeyEvent) {
        let num_partitions = self.partitions.len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                let i = self.cluster_state.partition_list.selected()
                    .map(|i| i.saturating_sub(1))
                    .unwrap_or(0);
                self.cluster_state.partition_list.select(Some(i));
                self.update_cluster_filter();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let i = self.cluster_state.partition_list.selected()
                    .map(|i| (i + 1).min(num_partitions.saturating_sub(1)))
                    .unwrap_or(0);
                self.cluster_state.partition_list.select(Some(i));
                self.update_cluster_filter();
            }
            KeyCode::Enter => {
                self.update_cluster_filter();
                self.cluster_state.node_table.select(Some(0));
            }
            KeyCode::Esc => {
                self.cluster_state.selected_partition = None;
                self.cluster_state.partition_list.select(None);
            }
            KeyCode::Tab => {
                // Shift focus between partition list and node table
                if self.cluster_state.node_table.selected().is_some() {
                    self.cluster_state.node_table.select(None);
                } else {
                    self.cluster_state.node_table.select(Some(0));
                }
            }
            _ => {}
        }
    }

    fn update_cluster_filter(&mut self) {
        if let Some(idx) = self.cluster_state.partition_list.selected() {
            if let Some(p) = self.partitions.get(idx) {
                self.cluster_state.selected_partition = Some(p.name.clone());
            }
        }
    }

    // ── Accounting tab key handler ────────────────────────────────────────────

    // ── Users tab key handler ─────────────────────────────────────────────────

    async fn handle_users_key(&mut self, key: KeyEvent) {
        if self.users_state.search_focused {
            // Search box is active — all input goes here
            match key.code {
                KeyCode::Enter => {
                    let user = self.users_state.input.trim().to_string();
                    if user.is_empty() {
                        self.users_state.error = Some(
                            "Please enter a username. Listing all users' jobs is not supported.".to_string()
                        );
                        self.users_state.search_focused = false;
                    } else {
                        self.users_state.searched_user = user.clone();
                        self.users_state.search_focused = false;
                        self.users_state.table_state.select(None);
                        self.users_state.show_details = false;
                        match self.client.get_jobs_for_user(&user).await {
                            Ok(jobs) => {
                                self.users_state.jobs = jobs;
                                self.users_state.error = None;
                            }
                            Err(e) => {
                                self.users_state.jobs.clear();
                                self.users_state.error = Some(format!("{e}"));
                            }
                        }
                    }
                }
                KeyCode::Esc => {
                    if !self.users_state.jobs.is_empty() {
                        self.users_state.search_focused = false;
                    }
                    self.users_state.input.clear();
                }
                KeyCode::Backspace => { self.users_state.input.pop(); }
                KeyCode::Char('u') if key.modifiers == KeyModifiers::CONTROL => {
                    self.users_state.input.clear();
                }
                KeyCode::Char(c) => { self.users_state.input.push(c); }
                _ => {}
            }
        } else {
            // Job list is active
            let len = self.users_state.jobs.len();
            match key.code {
                // Re-focus search box
                KeyCode::Char('/') | KeyCode::Char('i') => {
                    self.users_state.search_focused = true;
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    let i = self.users_state.table_state.selected()
                        .map(|i| (i + 1).min(len.saturating_sub(1))).unwrap_or(0);
                    self.users_state.table_state.select(Some(i));
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    let i = self.users_state.table_state.selected()
                        .map(|i| i.saturating_sub(1)).unwrap_or(0);
                    self.users_state.table_state.select(Some(i));
                }
                KeyCode::Enter => {
                    if len > 0 && self.users_state.table_state.selected().is_some() {
                        self.users_state.show_details = !self.users_state.show_details;
                    }
                }
                _ => {}
            }
        }
    }

    pub fn on_resize(&mut self, _w: u16, _h: u16) {}
}
