use std::f32::consts::{FRAC_PI_2, PI};

use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Id, Key, Layout, Margin, Popup,
    PopupCloseBehavior, Pos2, Rect, Response, RichText, ScrollArea, Sense, Shape, Stroke,
    StrokeKind, TextEdit, TextureHandle, TextureOptions, Ui, Vec2,
};
use time::{Date, Duration, Month};

use crate::account::{hash_password, prepare_new_account, validate_password, verify_password};
use crate::domain::{
    Account, List, Navigation, Snapshot, Subtask, Todo, friendly_due_date, sort_tasks, today_date,
    today_string, tomorrow_string, week_end_string,
};
use crate::storage::Storage;
use crate::theme;

const SIDEBAR_WIDTH: f32 = 238.0;
const DETAIL_WIDTH: f32 = 310.0;
const HEADER_HEIGHT: f32 = 42.0;
const SIDEBAR_ROW_HEIGHT: f32 = 38.0;
const TASK_ROW_HEIGHT: f32 = 38.0;

#[derive(Debug, Clone, Copy)]
enum NavIcon {
    Inbox,
    Star,
    Today,
    List,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ListMenuAction {
    Rename(String),
    Archive(String),
    Restore(String),
    Delete(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum DragPayload {
    List(String),
    Task(String),
}

/// 账户界面的两种状态：首次创建账户，或输入密码解锁已存在的账户。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuthView {
    Setup,
    Lock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackgroundChoice {
    Canal,
    WhiteGray,
    Orange,
    Green,
    Blue,
    SkyBlue,
    Red,
    Yellow,
    Purple,
    Pink,
    YellowPaper,
    Summer,
    GoldenAfternoon,
    WorkArea,
    ParisNight,
    BeachSunset,
    SnowForest,
    RetroDesktop,
    GoldenGate,
    PaleBlueDotSpace,
}

impl BackgroundChoice {
    const ALL: [Self; 20] = [
        Self::WhiteGray,
        Self::Orange,
        Self::Green,
        Self::Blue,
        Self::SkyBlue,
        Self::Red,
        Self::Yellow,
        Self::Purple,
        Self::Pink,
        Self::YellowPaper,
        Self::Canal,
        Self::Summer,
        Self::GoldenAfternoon,
        Self::WorkArea,
        Self::ParisNight,
        Self::BeachSunset,
        Self::SnowForest,
        Self::RetroDesktop,
        Self::GoldenGate,
        Self::PaleBlueDotSpace,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Canal => "canal",
            Self::WhiteGray => "white-gray",
            Self::Orange => "orange",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::SkyBlue => "sky-blue",
            Self::Red => "red",
            Self::Yellow => "yellow",
            Self::Purple => "purple",
            Self::Pink => "pink",
            Self::YellowPaper => "yellow-paper",
            Self::Summer => "summer",
            Self::GoldenAfternoon => "golden-afternoon",
            Self::WorkArea => "work-area",
            Self::ParisNight => "paris-night",
            Self::BeachSunset => "beach-sunset",
            Self::SnowForest => "snow-forest",
            Self::RetroDesktop => "retro-desktop",
            Self::GoldenGate => "golden-gate",
            Self::PaleBlueDotSpace => "pale-blue-dot-space",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Canal => "Canal",
            Self::WhiteGray => "White & gray",
            Self::Orange => "Orange gradient",
            Self::Green => "Green gradient",
            Self::Blue => "Blue gradient",
            Self::SkyBlue => "Sky blue gradient",
            Self::Red => "Red gradient",
            Self::Yellow => "Yellow gradient",
            Self::Purple => "Purple gradient",
            Self::Pink => "Pink gradient",
            Self::YellowPaper => "Yellow paper",
            Self::Summer => "Relaxing summer",
            Self::GoldenAfternoon => "Golden afternoon",
            Self::WorkArea => "Work area",
            Self::ParisNight => "Paris at night",
            Self::BeachSunset => "Afternoon beach sunset",
            Self::SnowForest => "Snow forest",
            Self::RetroDesktop => "Retro desktop pattern",
            Self::GoldenGate => "Golden Gate Bridge",
            Self::PaleBlueDotSpace => "Pale Blue Dot",
        }
    }

    fn from_id(value: &str) -> Option<Self> {
        match value {
            "japan-onsen-night" => Some(Self::SnowForest),
            "sf-startup" => Some(Self::GoldenGate),
            "pale-blue-dots" => Some(Self::PaleBlueDotSpace),
            _ => Self::ALL.into_iter().find(|choice| choice.id() == value),
        }
    }

    fn gradient(self) -> Option<(Color32, Color32)> {
        match self {
            Self::WhiteGray => Some((
                Color32::from_rgb(248, 248, 246),
                Color32::from_rgb(198, 204, 207),
            )),
            Self::Orange => Some((
                Color32::from_rgb(249, 184, 105),
                Color32::from_rgb(204, 85, 42),
            )),
            Self::Green => Some((
                Color32::from_rgb(139, 188, 146),
                Color32::from_rgb(47, 99, 78),
            )),
            Self::Blue => Some((
                Color32::from_rgb(126, 189, 224),
                Color32::from_rgb(39, 86, 139),
            )),
            Self::SkyBlue => Some((
                Color32::from_rgb(211, 241, 255),
                Color32::from_rgb(72, 169, 220),
            )),
            Self::Red => Some((
                Color32::from_rgb(224, 126, 116),
                Color32::from_rgb(133, 43, 54),
            )),
            Self::Yellow => Some((
                Color32::from_rgb(250, 225, 119),
                Color32::from_rgb(211, 158, 38),
            )),
            Self::Purple => Some((
                Color32::from_rgb(194, 166, 222),
                Color32::from_rgb(94, 62, 135),
            )),
            Self::Pink => Some((
                Color32::from_rgb(247, 191, 207),
                Color32::from_rgb(191, 103, 139),
            )),
            Self::YellowPaper => Some((
                Color32::from_rgb(255, 248, 205),
                Color32::from_rgb(226, 204, 142),
            )),
            _ => None,
        }
    }
}

struct PhotoBackground {
    texture: TextureHandle,
    size: Vec2,
}

struct BackgroundTextures {
    canal: PhotoBackground,
    summer: PhotoBackground,
    golden_afternoon: PhotoBackground,
    work_area: PhotoBackground,
    paris_night: PhotoBackground,
    beach_sunset: PhotoBackground,
    snow_forest: PhotoBackground,
    retro_desktop: PhotoBackground,
    golden_gate: PhotoBackground,
    pale_blue_dot_space: PhotoBackground,
}

pub struct Mustardlist {
    storage: Storage,
    snapshot: Snapshot,
    navigation: Navigation,
    selected_task: Option<String>,
    new_task: String,
    new_list: String,
    new_subtask: String,
    search: String,
    show_search: bool,
    show_completed: bool,
    show_archived: bool,
    quick_due: Option<String>,
    quick_calendar_month: Date,
    detail_calendar_month: Date,
    quick_starred: bool,
    renaming_list: bool,
    rename_list: String,
    focus_rename_list: bool,
    error: Option<String>,
    focus_search: bool,
    background_choice: BackgroundChoice,
    backgrounds: BackgroundTextures,
    /// 已创建的本机账户；为 `None` 时界面处于创建账户流程。
    account: Option<Account>,
    /// 当前账户界面处于创建还是解锁流程。
    auth_view: AuthView,
    /// 是否已通过密码校验进入主界面；为 `false` 时只渲染账户界面。
    unlocked: bool,
    /// 是否需要在下一帧把输入焦点交给账户界面的输入框。
    focus_auth: bool,
    /// 创建账户时输入的用户名。
    auth_username: String,
    /// 创建或解锁时输入的密码明文，提交后立即清空。
    auth_password: String,
    /// 创建账户时再次输入的确认密码明文，提交后立即清空。
    auth_confirm: String,
    /// 账户界面的校验或存储错误提示。
    auth_error: Option<String>,
    /// 是否显示修改密码窗口。
    show_change_password: bool,
    /// 修改密码窗口中输入的当前密码明文。
    current_password: String,
    /// 修改密码窗口中输入的新密码明文。
    new_password: String,
    /// 修改密码窗口中输入的确认新密码明文。
    confirm_new_password: String,
    /// 修改密码窗口中的错误提示。
    change_password_error: Option<String>,
}

impl Mustardlist {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        theme::configure(&creation_context.egui_ctx);

        let (storage, mut startup_error) = match Storage::open_default() {
            Ok(storage) => (storage, None),
            Err(error) => {
                let memory = Storage::open_memory().unwrap_or_else(|fallback_error| {
                    panic!("could not initialize Mustardlist storage: {error}; {fallback_error}")
                });
                (
                    memory,
                    Some(format!(
                        "Mustardlist could not open its local database, so this session is temporary: {error}"
                    )),
                )
            }
        };

        let account = match storage.load_account() {
            Ok(account) => account,
            Err(error) => {
                if startup_error.is_none() {
                    startup_error = Some(error.to_string());
                }
                None
            }
        };
        let auth_view = if account.is_some() {
            AuthView::Lock
        } else {
            AuthView::Setup
        };

        let snapshot = storage.load().unwrap_or_default();
        let navigation = storage
            .load_setting("selected_navigation")
            .ok()
            .flatten()
            .and_then(|value| decode_navigation(&value, &snapshot))
            .unwrap_or(Navigation::Inbox);
        let backgrounds = load_backgrounds(&creation_context.egui_ctx);
        let background_choice = load_background_choice(&storage, &navigation);

        Self {
            storage,
            snapshot,
            navigation,
            selected_task: None,
            new_task: String::new(),
            new_list: String::new(),
            new_subtask: String::new(),
            search: String::new(),
            show_search: false,
            show_completed: false,
            show_archived: false,
            quick_due: None,
            quick_calendar_month: month_start(today_date()),
            detail_calendar_month: month_start(today_date()),
            quick_starred: false,
            renaming_list: false,
            rename_list: String::new(),
            focus_rename_list: false,
            error: startup_error,
            focus_search: false,
            background_choice,
            backgrounds,
            account,
            auth_view,
            unlocked: false,
            focus_auth: true,
            auth_username: String::new(),
            auth_password: String::new(),
            auth_confirm: String::new(),
            auth_error: None,
            show_change_password: false,
            current_password: String::new(),
            new_password: String::new(),
            confirm_new_password: String::new(),
            change_password_error: None,
        }
    }

    /// 渲染账户创建/解锁界面。未解锁时主界面与数据都不会显示。
    fn auth_screen(&mut self, ui: &mut Ui) {
        let setup = self.auth_view == AuthView::Setup;
        egui::Area::new(Id::new("account_auth_screen"))
            .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                Frame::new()
                    .fill(Color32::from_rgb(250, 250, 248))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(205, 210, 212)))
                    .corner_radius(6)
                    .inner_margin(Margin::same(24))
                    .shadow(egui::Shadow {
                        offset: [0, 6],
                        blur: 24,
                        spread: 0,
                        color: Color32::from_rgba_unmultiplied(10, 20, 24, 90),
                    })
                    .show(ui, |ui| {
                        ui.set_min_width(300.0);
                        ui.set_max_width(300.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Mustardlist")
                                    .size(20.0)
                                    .strong()
                                    .color(theme::INK),
                            );
                        });
                        ui.add_space(4.0);
                        let heading = if setup {
                            "Create your local account"
                        } else {
                            "Unlock Mustardlist"
                        };
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new(heading).size(13.0).color(theme::MUTED));
                        });
                        ui.add_space(14.0);

                        let username_response = if setup {
                            field_label(ui, "USERNAME");
                            let response = ui.add(
                                TextEdit::singleline(&mut self.auth_username)
                                    .id_salt("auth_username")
                                    .hint_text("Your name")
                                    .font(FontId::proportional(13.0))
                                    .desired_width(f32::INFINITY)
                                    .vertical_align(Align::Center)
                                    .margin(Margin::symmetric(8, 6)),
                            );
                            ui.add_space(8.0);
                            Some(response)
                        } else {
                            if let Some(account) = &self.account {
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new(format!("Signed in as {}", account.username))
                                            .size(12.0)
                                            .color(theme::MUTED),
                                    );
                                });
                                ui.add_space(8.0);
                            }
                            None
                        };

                        field_label(ui, "PASSWORD");
                        let password_response = password_field(
                            ui,
                            &mut self.auth_password,
                            "auth_password",
                            if setup { "At least 8 characters" } else { "" },
                        );
                        let confirm_response = if setup {
                            ui.add_space(8.0);
                            field_label(ui, "CONFIRM PASSWORD");
                            Some(password_field(
                                ui,
                                &mut self.auth_confirm,
                                "auth_confirm",
                                "Repeat your password",
                            ))
                        } else {
                            None
                        };

                        if self.focus_auth {
                            match &username_response {
                                Some(response) => response.request_focus(),
                                None => password_response.request_focus(),
                            }
                            self.focus_auth = false;
                        }

                        if let Some(error) = &self.auth_error {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(error)
                                    .size(12.0)
                                    .color(Color32::from_rgb(166, 42, 34)),
                            );
                        }

                        ui.add_space(14.0);
                        let action = if setup { "Create account" } else { "Unlock" };
                        let submitted = ui
                            .add_sized(
                                [ui.available_width(), 34.0],
                                egui::Button::new(RichText::new(action).size(13.0).color(Color32::WHITE))
                                    .fill(theme::BLUE)
                                    .corner_radius(4),
                            )
                            .clicked();
                        if setup {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(
                                    "Stored only on this computer. If you forget this password, your local data cannot be recovered.",
                                )
                                .size(11.0)
                                .color(theme::MUTED),
                            );
                        }
                        let enter_pressed =
                            ui.input(|input| input.key_pressed(Key::Enter));
                        let mut submit = submitted;
                        if let Some(confirm) = &confirm_response {
                            if confirm.lost_focus() && enter_pressed {
                                submit = true;
                            }
                            if password_response.lost_focus() && enter_pressed {
                                confirm.request_focus();
                                submit = false;
                            }
                        } else if password_response.lost_focus() && enter_pressed {
                            submit = true;
                        }
                        if submit {
                            self.submit_auth();
                        }
                    });
            });
    }

    /// 处理账户界面的提交动作：创建账户时校验并保存哈希，解锁时校验密码。
    fn submit_auth(&mut self) {
        match self.auth_view {
            AuthView::Setup => {
                match prepare_new_account(
                    &self.auth_username,
                    &self.auth_password,
                    &self.auth_confirm,
                ) {
                    Ok((username, password_hash)) => {
                        let account = Account {
                            username,
                            password_hash,
                        };
                        match self.storage.save_account(&account) {
                            Ok(()) => {
                                self.account = Some(account);
                                self.unlocked = true;
                                self.error = None;
                                self.clear_auth_inputs();
                            }
                            Err(error) => {
                                self.auth_error =
                                    Some(format!("Could not save the account: {error}"));
                            }
                        }
                    }
                    Err(error) => self.auth_error = Some(error.to_string()),
                }
            }
            AuthView::Lock => {
                let Some(account) = self.account.clone() else {
                    self.auth_view = AuthView::Setup;
                    self.auth_error = Some(String::from(
                        "No local account found. Create one to continue.",
                    ));
                    self.focus_auth = true;
                    return;
                };
                if verify_password(&self.auth_password, &account.password_hash) {
                    self.unlocked = true;
                    self.error = None;
                    self.clear_auth_inputs();
                } else {
                    self.auth_error = Some(String::from("Incorrect password. Try again."));
                    self.auth_password.clear();
                    self.focus_auth = true;
                }
            }
        }
    }

    /// 清空账户界面输入的用户名与密码明文，并清除账户界面错误提示。
    fn clear_auth_inputs(&mut self) {
        self.auth_username.clear();
        self.auth_password.clear();
        self.auth_confirm.clear();
        self.auth_error = None;
    }

    /// 立即锁定应用：回到解锁界面并清空所有密码输入框。
    fn lock_now(&mut self) {
        self.unlocked = false;
        self.auth_view = AuthView::Lock;
        self.focus_auth = true;
        self.selected_task = None;
        self.show_change_password = false;
        self.clear_auth_inputs();
        self.clear_change_password_inputs();
    }

    /// 清空修改密码窗口中的三个密码输入框与错误提示。
    fn clear_change_password_inputs(&mut self) {
        self.current_password.clear();
        self.new_password.clear();
        self.confirm_new_password.clear();
        self.change_password_error = None;
    }

    /// 渲染修改密码窗口，校验当前密码后保存新的 Argon2 哈希。
    fn change_password_window(&mut self, context: &egui::Context) {
        if !self.show_change_password {
            return;
        }
        let mut open = true;
        let mut close = false;
        egui::Window::new("Change password")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .open(&mut open)
            .show(context, |ui| {
                ui.set_min_width(280.0);
                field_label(ui, "CURRENT PASSWORD");
                password_field(
                    ui,
                    &mut self.current_password,
                    "change_current_password",
                    "Current password",
                );
                ui.add_space(8.0);
                field_label(ui, "NEW PASSWORD");
                password_field(
                    ui,
                    &mut self.new_password,
                    "change_new_password",
                    "At least 8 characters",
                );
                ui.add_space(8.0);
                field_label(ui, "CONFIRM NEW PASSWORD");
                password_field(
                    ui,
                    &mut self.confirm_new_password,
                    "change_confirm_password",
                    "Repeat the new password",
                );
                if let Some(error) = &self.change_password_error {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(error)
                            .size(12.0)
                            .color(Color32::from_rgb(166, 42, 34)),
                    );
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            [140.0, 30.0],
                            egui::Button::new(
                                RichText::new("Update password").color(Color32::WHITE),
                            )
                            .fill(theme::BLUE)
                            .corner_radius(4),
                        )
                        .clicked()
                        && self.try_update_password()
                    {
                        close = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                });
                if ui.input(|input| input.key_pressed(Key::Enter)) && self.try_update_password() {
                    close = true;
                }
            });
        if close || !open {
            self.show_change_password = false;
            self.clear_change_password_inputs();
        }
    }

    /// 校验当前密码、新密码与确认密码，成功后写入新哈希并返回 `true`。
    fn try_update_password(&mut self) -> bool {
        let Some(account) = self.account.clone() else {
            self.change_password_error = Some(String::from("No local account found."));
            return false;
        };
        if !verify_password(&self.current_password, &account.password_hash) {
            self.change_password_error = Some(String::from("Current password is incorrect."));
            return false;
        }
        if let Err(error) = validate_password(&self.new_password) {
            self.change_password_error = Some(error.to_string());
            return false;
        }
        if self.new_password != self.confirm_new_password {
            self.change_password_error = Some(String::from("New passwords do not match."));
            return false;
        }
        if self.new_password == self.current_password {
            self.change_password_error = Some(String::from(
                "New password must be different from the current password.",
            ));
            return false;
        }
        match hash_password(&self.new_password) {
            Ok(password_hash) => match self.storage.update_account_password(&password_hash) {
                Ok(()) => {
                    self.account = Some(Account {
                        username: account.username,
                        password_hash,
                    });
                    self.clear_change_password_inputs();
                    true
                }
                Err(error) => {
                    self.change_password_error =
                        Some(format!("Could not update the password: {error}"));
                    false
                }
            },
            Err(error) => {
                self.change_password_error = Some(error.to_string());
                false
            }
        }
    }

    fn handle_shortcuts(&mut self, ui: &mut Ui) {
        if ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, Key::F)) {
            self.show_search = true;
            self.focus_search = true;
        }

        if ui.input(|input| input.key_pressed(Key::Escape)) {
            if self.renaming_list {
                self.renaming_list = false;
                self.rename_list.clear();
            } else if self.selected_task.is_some() {
                self.selected_task = None;
            } else if self.show_search {
                self.show_search = false;
                self.search.clear();
            }
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        self.sidebar_header(ui);

        let footer_height = 33.0;
        let scroll_height = (ui.available_height() - footer_height - SIDEBAR_ROW_HEIGHT).max(0.0);
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(scroll_height)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                self.sidebar_navigation(ui);
            });

        self.add_list_control(ui);
        self.sidebar_footer(ui, footer_height);
    }

    fn sidebar_header(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, HEADER_HEIGHT), Sense::hover());
        let avatar = Rect::from_min_size(rect.min + egui::vec2(10.0, 8.5), egui::vec2(25.0, 25.0));
        let account_response = ui.interact(avatar, Id::new("account_menu"), Sense::click());
        let painter = ui.painter();
        painter.rect_filled(rect, 0, Color32::from_rgba_unmultiplied(250, 250, 248, 248));
        painter.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0, Color32::from_rgb(205, 210, 212)),
        );

        painter.rect(
            avatar,
            3,
            Color32::from_rgb(47, 126, 165),
            Stroke::new(
                1.0,
                if account_response.hovered() {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(36, 99, 132)
                },
            ),
            StrokeKind::Inside,
        );
        let initial = self
            .account
            .as_ref()
            .and_then(|account| account.username.chars().next())
            .map(|character| character.to_uppercase().to_string())
            .unwrap_or_else(|| String::from("M"));
        painter.text(
            avatar.center(),
            Align2::CENTER_CENTER,
            &initial,
            FontId::proportional(12.0),
            Color32::WHITE,
        );
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Mustardlist",
            FontId::proportional(15.0),
            theme::MUTED,
        );

        let search_rect = Rect::from_center_size(
            egui::pos2(rect.right() - 29.0, rect.center().y),
            egui::vec2(34.0, 32.0),
        );
        let search_response = ui.interact(search_rect, Id::new("open_search"), Sense::click());
        if search_response.hovered() {
            painter.rect_filled(search_rect.shrink(4.0), 4, Color32::from_gray(228));
        }
        paint_search(painter, search_rect.center(), theme::MUTED);
        if search_response.clicked() {
            self.show_search = true;
            self.focus_search = true;
        }

        let username = self
            .account
            .as_ref()
            .map(|account| account.username.clone())
            .unwrap_or_default();
        let mut change_password = false;
        let mut lock_now = false;
        let account_button = account_response.on_hover_text(format!("Account: {username}"));
        Popup::menu(&account_button)
            .id(account_button.id.with("account_menu_popup"))
            .width(180.0)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_min_width(164.0);
                ui.label(RichText::new(&username).strong().color(theme::INK));
                ui.separator();
                if ui.button("Change password…").clicked() {
                    change_password = true;
                    ui.close();
                }
                if ui.button("Lock now").clicked() {
                    lock_now = true;
                    ui.close();
                }
            });
        if change_password {
            self.show_change_password = true;
            self.clear_change_password_inputs();
        }
        if lock_now {
            self.lock_now();
        }
    }

    fn sidebar_navigation(&mut self, ui: &mut Ui) {
        let rows = [
            (
                NavIcon::Inbox,
                String::from("Inbox"),
                Navigation::Inbox,
                self.count_for(&Navigation::Inbox),
            ),
            (
                NavIcon::Star,
                String::from("Starred"),
                Navigation::Starred,
                self.count_for(&Navigation::Starred),
            ),
            (
                NavIcon::Today,
                String::from("Today"),
                Navigation::Today,
                self.count_for(&Navigation::Today),
            ),
        ];

        for (icon, label, target, count) in rows {
            let selected = self.navigation == target;
            let response = sidebar_nav_row(ui, icon, &label, count, selected, false);
            if matches!(target, Navigation::Inbox) {
                self.sidebar_task_drop_target(
                    ui,
                    &response,
                    self.snapshot.inbox_id().map(str::to_owned),
                );
            }
            if response.clicked() {
                self.navigate(target);
            }
        }

        let active_lists: Vec<_> = self
            .snapshot
            .lists
            .iter()
            .filter(|list| !list.is_inbox && !list.archived)
            .cloned()
            .collect();
        for list in active_lists {
            self.sidebar_list_row(ui, &list, false);
        }

        let archived_lists: Vec<_> = self
            .snapshot
            .lists
            .iter()
            .filter(|list| !list.is_inbox && list.archived)
            .cloned()
            .collect();
        if !archived_lists.is_empty() {
            let marker = if self.show_archived { "▾" } else { "▸" };
            let label = format!("{marker}  Archived ({})", archived_lists.len());
            let response = ui.add_sized(
                [ui.available_width(), 30.0],
                egui::Button::new(RichText::new(label).size(11.0).color(theme::MUTED)).frame(false),
            );
            if response.clicked() {
                self.show_archived = !self.show_archived;
            }
            if self.show_archived {
                for list in archived_lists {
                    self.sidebar_list_row(ui, &list, true);
                }
            }
        }
    }

    fn sidebar_list_row(&mut self, ui: &mut Ui, list: &List, archived: bool) {
        let navigation = Navigation::List(list.id.clone());
        if !archived && self.renaming_list && self.navigation == navigation {
            self.sidebar_inline_rename_row(ui);
            return;
        }
        let count = self.count_for(&navigation);
        let response = sidebar_nav_row(
            ui,
            NavIcon::List,
            &list.name,
            count,
            self.navigation == navigation,
            !archived,
        );
        if !archived {
            response.dnd_set_drag_payload(DragPayload::List(list.id.clone()));
            if response.dragged() {
                egui::DragAndDrop::set_payload(ui.ctx(), DragPayload::List(list.id.clone()));
            }
        }

        if let Some(payload) = response.dnd_hover_payload::<DragPayload>() {
            match payload.as_ref() {
                DragPayload::List(source_id) if !archived && source_id != &list.id => {
                    let after = ui
                        .ctx()
                        .pointer_hover_pos()
                        .is_some_and(|position| position.y >= response.rect.center().y);
                    let y = if after {
                        response.rect.bottom()
                    } else {
                        response.rect.top()
                    };
                    ui.painter().line_segment(
                        [
                            egui::pos2(response.rect.left() + 8.0, y),
                            egui::pos2(response.rect.right() - 8.0, y),
                        ],
                        Stroke::new(2.5, theme::BLUE),
                    );
                }
                DragPayload::Task(_) if !archived => {
                    ui.painter().rect_stroke(
                        response.rect.shrink(1.5),
                        2,
                        Stroke::new(2.0, theme::BLUE),
                        StrokeKind::Inside,
                    );
                }
                _ => {}
            }
        }

        let dropped = response.dnd_release_payload::<DragPayload>();
        let mut action = None;
        response.context_menu(|ui| {
            ui.set_min_width(142.0);
            if !archived && ui.button("Rename list").clicked() {
                action = Some(ListMenuAction::Rename(list.id.clone()));
                ui.close();
            }
            let archive_label = if archived {
                "Restore list"
            } else {
                "Archive list"
            };
            if ui.button(archive_label).clicked() {
                action = Some(if archived {
                    ListMenuAction::Restore(list.id.clone())
                } else {
                    ListMenuAction::Archive(list.id.clone())
                });
                ui.close();
            }
            ui.separator();
            if ui
                .button(RichText::new("Delete list").color(Color32::from_rgb(166, 42, 34)))
                .clicked()
            {
                action = Some(ListMenuAction::Delete(list.id.clone()));
                ui.close();
            }
        });

        if response.clicked() {
            self.navigate(navigation);
        }
        if let Some(action) = action {
            self.handle_list_menu_action(action);
        }
        if let Some(payload) = dropped {
            match payload.as_ref() {
                DragPayload::List(source_id) if !archived => {
                    let after = ui
                        .ctx()
                        .pointer_hover_pos()
                        .is_some_and(|position| position.y >= response.rect.center().y);
                    self.reorder_list(source_id, &list.id, after);
                }
                DragPayload::Task(task_id) if !archived => {
                    self.move_task_to_list(task_id, &list.id);
                }
                _ => {}
            }
        }
    }

    fn sidebar_task_drop_target(
        &mut self,
        ui: &mut Ui,
        response: &Response,
        destination: Option<String>,
    ) {
        let Some(destination) = destination else {
            return;
        };
        if matches!(
            response.dnd_hover_payload::<DragPayload>().as_deref(),
            Some(DragPayload::Task(_))
        ) {
            ui.painter().rect_stroke(
                response.rect.shrink(1.5),
                2,
                Stroke::new(2.0, theme::BLUE),
                StrokeKind::Inside,
            );
        }
        if let Some(payload) = response.dnd_release_payload::<DragPayload>()
            && let DragPayload::Task(task_id) = payload.as_ref()
        {
            self.move_task_to_list(task_id, &destination);
        }
    }

    fn add_list_control(&mut self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), SIDEBAR_ROW_HEIGHT),
            Sense::hover(),
        );
        let field_rect = Rect::from_min_max(
            egui::pos2(rect.left() + 33.0, rect.top()),
            egui::pos2(rect.right() - 8.0, rect.bottom()),
        );
        ui.painter().text(
            egui::pos2(rect.left() + 16.0, rect.center().y),
            Align2::CENTER_CENTER,
            "+",
            FontId::proportional(18.0),
            theme::MUTED,
        );
        let response = ui
            .scope_builder(egui::UiBuilder::new().max_rect(field_rect), |ui| {
                ui.add_sized(
                    field_rect.size(),
                    TextEdit::singleline(&mut self.new_list)
                        .hint_text(RichText::new("Add a list…").color(Color32::from_gray(158)))
                        .frame(Frame::NONE)
                        .margin(Margin::symmetric(2, 0))
                        .vertical_align(Align::Center),
                )
            })
            .inner;
        if response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
            self.create_list();
        }
    }

    fn sidebar_inline_rename_row(&mut self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), SIDEBAR_ROW_HEIGHT),
            Sense::hover(),
        );
        let painter = ui.painter();
        painter.rect_filled(rect, 0, theme::SELECTED_BLUE);
        painter.rect_filled(
            Rect::from_min_max(rect.min, egui::pos2(rect.right(), rect.center().y)),
            0,
            Color32::from_rgba_unmultiplied(112, 194, 224, 38),
        );
        painter.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0, Color32::from_rgb(220, 222, 223)),
        );
        let icon_rect = Rect::from_center_size(
            egui::pos2(rect.left() + 20.0, rect.center().y),
            egui::vec2(18.0, 18.0),
        );
        paint_nav_icon(painter, icon_rect, NavIcon::List, Color32::WHITE);

        let edit_rect = Rect::from_min_max(
            egui::pos2(rect.left() + 35.0, rect.top() + 2.0),
            egui::pos2(rect.right() - 9.0, rect.bottom() - 2.0),
        );
        let response = ui
            .scope_builder(egui::UiBuilder::new().max_rect(edit_rect), |ui| {
                ui.add_sized(
                    edit_rect.size(),
                    TextEdit::singleline(&mut self.rename_list)
                        .id_salt("sidebar_list_rename")
                        .font(FontId::proportional(13.0))
                        .text_color(Color32::WHITE)
                        .frame(Frame::NONE)
                        .vertical_align(Align::Center)
                        .margin(Margin::symmetric(1, 0)),
                )
            })
            .inner;
        if self.focus_rename_list {
            response.request_focus();
            self.focus_rename_list = false;
        }
        if response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
            self.save_list_name();
        }
    }

    fn sidebar_footer(&mut self, ui: &mut Ui, height: f32) {
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, 0, Color32::from_rgba_unmultiplied(238, 241, 241, 252));
        painter.line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(1.0, Color32::from_rgb(205, 210, 212)),
        );
        painter.text(
            egui::pos2(rect.left() + 10.0, rect.center().y),
            Align2::LEFT_CENTER,
            "OFFLINE",
            FontId::proportional(9.0),
            theme::FAINT,
        );
    }

    fn workspace(&mut self, ui: &mut Ui) {
        paint_background(ui, &self.backgrounds, self.background_choice);

        Frame::new()
            .inner_margin(Margin::symmetric(14, 14))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(7.0, 7.0);
                self.quick_add(ui);
                if self.show_search {
                    self.search_bar(ui);
                }
                if self.error.is_some() {
                    self.error_banner(ui);
                }
                self.workspace_content(ui);
            });

        self.background_settings(ui);
    }

    fn background_settings(&mut self, ui: &mut Ui) {
        let current = self.background_choice;
        let backgrounds = &self.backgrounds;
        let mut chosen = None;
        let workspace_width = ui.max_rect().width();
        let detail_offset = if self.selected_task.is_some() && workspace_width >= 600.0 {
            DETAIL_WIDTH.min((workspace_width * 0.42).max(250.0)) + 8.0
        } else {
            0.0
        };

        egui::Area::new(Id::new("background_settings"))
            .anchor(
                Align2::RIGHT_BOTTOM,
                egui::vec2(-14.0 - detail_offset, -14.0),
            )
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                let button =
                    background_gear_button(ui).on_hover_text("Change this list's background");

                Popup::menu(&button)
                    .id(button.id.with("background_picker"))
                    .width(324.0)
                    .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                    .show(|ui| {
                        ui.set_min_width(308.0);
                        ui.label(
                            RichText::new("LIST BACKGROUND")
                                .size(10.0)
                                .strong()
                                .color(theme::MUTED),
                        );
                        ui.add_space(5.0);
                        egui::Grid::new("background_thumbnail_grid")
                            .num_columns(5)
                            .spacing(egui::vec2(8.0, 8.0))
                            .show(ui, |ui| {
                                for (index, choice) in BackgroundChoice::ALL.into_iter().enumerate()
                                {
                                    if background_thumbnail(
                                        ui,
                                        backgrounds,
                                        choice,
                                        choice == current,
                                    )
                                    .clicked()
                                    {
                                        chosen = Some(choice);
                                        ui.close();
                                    }
                                    if (index + 1) % 5 == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });
            });

        if let Some(choice) = chosen {
            self.set_background_choice(choice);
        }
    }

    fn set_background_choice(&mut self, choice: BackgroundChoice) {
        self.background_choice = choice;
        let key = background_setting_key(&self.navigation);
        if let Err(error) = self.storage.save_setting(&key, choice.id()) {
            self.error = Some(error.to_string());
        }
    }

    fn quick_add(&mut self, ui: &mut Ui) {
        Frame::new()
            .fill(theme::QUICK_BAR)
            .stroke(Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(20, 20, 18, 190),
            ))
            .corner_radius(4)
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 31.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let field_width = (ui.available_width() - 70.0).max(80.0);
                        ui.visuals_mut().text_cursor.stroke = Stroke::new(1.5, Color32::WHITE);
                        let hint =
                            format!("Add a task to {}…", self.navigation.title(&self.snapshot));
                        let response = ui.add_sized(
                            [field_width, 30.0],
                            TextEdit::singleline(&mut self.new_task)
                                .hint_text(RichText::new(hint.clone()).color(Color32::TRANSPARENT))
                                .font(FontId::proportional(13.0))
                                .text_color(Color32::WHITE)
                                .vertical_align(Align::Center)
                                .frame(Frame::NONE)
                                .margin(Margin::symmetric(3, 0)),
                        );
                        if self.new_task.is_empty() && !response.has_focus() {
                            ui.painter().text(
                                egui::pos2(response.rect.left() + 3.0, response.rect.center().y),
                                Align2::LEFT_CENTER,
                                hint,
                                FontId::proportional(13.0),
                                Color32::from_white_alpha(165),
                            );
                        }
                        if response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter))
                        {
                            self.create_task();
                        }

                        let calendar = quick_calendar_button(ui, self.quick_due.is_some())
                            .on_hover_text(match self.quick_due.as_deref() {
                                Some(date) => format!(
                                    "Due {} — click to choose another date",
                                    friendly_due_date(date)
                                ),
                                None => String::from("Choose a due date"),
                            });
                        quick_date_picker(
                            &calendar,
                            &mut self.quick_due,
                            &mut self.quick_calendar_month,
                        );
                        if quick_star_button(ui, self.quick_starred).clicked() {
                            self.quick_starred = !self.quick_starred;
                        }
                    },
                );
            });
    }

    fn search_bar(&mut self, ui: &mut Ui) {
        Frame::new()
            .fill(theme::QUICK_BAR)
            .stroke(Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(20, 20, 18, 190),
            ))
            .corner_radius(4)
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 31.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.visuals_mut().text_cursor.stroke = Stroke::new(1.5, Color32::WHITE);
                        paint_search(
                            ui.painter(),
                            egui::pos2(ui.cursor().left() + 9.0, ui.cursor().center().y),
                            Color32::from_white_alpha(195),
                        );
                        ui.add_space(18.0);
                        let field_width = (ui.available_width() - 34.0).max(80.0);
                        let response = ui.add_sized(
                            [field_width, 30.0],
                            TextEdit::singleline(&mut self.search)
                                .id_salt("task_search")
                                .hint_text(
                                    RichText::new("Search this list").color(Color32::TRANSPARENT),
                                )
                                .font(FontId::proportional(13.0))
                                .text_color(Color32::WHITE)
                                .vertical_align(Align::Center)
                                .frame(Frame::NONE)
                                .margin(Margin::symmetric(3, 0)),
                        );
                        if self.search.is_empty() && !response.has_focus() {
                            ui.painter().text(
                                egui::pos2(response.rect.left() + 3.0, response.rect.center().y),
                                Align2::LEFT_CENTER,
                                "Search this list",
                                FontId::proportional(13.0),
                                Color32::from_white_alpha(150),
                            );
                        }
                        if self.focus_search {
                            response.request_focus();
                            self.focus_search = false;
                        }
                        if ui
                            .add_sized(
                                [30.0, 30.0],
                                egui::Button::new(
                                    RichText::new("×").size(18.0).color(Color32::WHITE),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            self.search.clear();
                            self.show_search = false;
                        }
                    },
                );
            });
    }

    fn error_banner(&mut self, ui: &mut Ui) {
        let Some(message) = self.error.clone() else {
            return;
        };
        Frame::new()
            .fill(Color32::from_rgb(138, 31, 27))
            .corner_radius(4)
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(message).color(Color32::WHITE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("×").size(17.0).color(Color32::WHITE),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            self.error = None;
                        }
                    });
                });
            });
    }

    fn workspace_content(&mut self, ui: &mut Ui) {
        let size = ui.available_size();
        let show_details = self.selected_task.is_some() && size.x >= 600.0;
        if show_details {
            let detail_width = DETAIL_WIDTH.min((size.x * 0.42).max(250.0));
            let list_width = (size.x - detail_width - 8.0).max(220.0);
            let click_position = ui.input(|input| {
                input
                    .pointer
                    .primary_clicked()
                    .then(|| input.pointer.interact_pos())
                    .flatten()
            });
            let list_hit_regions = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let list = ui.allocate_ui_with_layout(
                        egui::vec2(list_width, size.y),
                        Layout::top_down(Align::Min),
                        |ui| {
                            let viewport = ui.max_rect();
                            let task_rows = self.task_list(ui);
                            (viewport, task_rows)
                        },
                    );
                    ui.allocate_ui_with_layout(
                        egui::vec2(detail_width, size.y),
                        Layout::top_down(Align::Min),
                        |ui| self.details_panel(ui),
                    );
                    list.inner
                })
                .inner;

            if let Some(position) = click_position {
                let (viewport, task_rows) = list_hit_regions;
                if viewport.contains(position)
                    && !task_rows.iter().any(|rect| rect.contains(position))
                {
                    self.selected_task = None;
                    self.new_subtask.clear();
                }
            }
        } else {
            ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
                self.task_list(ui);
            });
        }
    }

    fn task_list(&mut self, ui: &mut Ui) -> Vec<Rect> {
        let visible = self.visible_tasks_owned();
        let active: Vec<_> = visible
            .iter()
            .filter(|task| !task.completed)
            .cloned()
            .collect();
        let completed: Vec<_> = visible
            .iter()
            .filter(|task| task.completed)
            .cloned()
            .collect();
        let completed_view = self.navigation == Navigation::Completed;
        let primary = if completed_view { &completed } else { &active };

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                let mut hit_regions = Vec::new();
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 4.0;
                if primary.is_empty() {
                    self.empty_state(ui, completed_view);
                } else {
                    for task in primary {
                        hit_regions.push(self.task_row(ui, task));
                    }
                }

                if !completed_view && !completed.is_empty() {
                    ui.add_space(2.0);
                    let marker = if self.show_completed { "▾" } else { "▸" };
                    let label = format!("{marker}  Completed ({})", completed.len());
                    let completed_toggle = ui.add(
                        egui::Button::new(
                            RichText::new(label)
                                .size(11.0)
                                .color(Color32::from_white_alpha(215)),
                        )
                        .frame(false),
                    );
                    hit_regions.push(completed_toggle.rect);
                    if completed_toggle.clicked() {
                        self.show_completed = !self.show_completed;
                    }
                    if self.show_completed {
                        for task in &completed {
                            hit_regions.push(self.task_row(ui, task));
                        }
                    }
                }
                hit_regions
            })
            .inner
    }

    fn empty_state(&self, ui: &mut Ui, completed_view: bool) {
        let message = if self.search.is_empty() {
            if completed_view {
                "No completed tasks yet"
            } else {
                "This list is wonderfully clear"
            }
        } else {
            "No tasks match your search"
        };
        ui.add_space(26.0);
        ui.vertical_centered(|ui| {
            let (check_rect, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::hover());
            paint_checkmark(
                ui.painter(),
                check_rect.shrink(5.0),
                Color32::from_white_alpha(180),
                2.4,
            );
            ui.label(
                RichText::new(message)
                    .size(14.0)
                    .strong()
                    .color(Color32::from_white_alpha(220)),
            );
        });
    }

    fn task_row(&mut self, ui: &mut Ui, task: &Todo) -> Rect {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, TASK_ROW_HEIGHT), Sense::hover());
        let id = Id::new(("task_row", task.id.as_str()));
        let checkbox_rect = Rect::from_center_size(
            egui::pos2(rect.left() + 16.0, rect.center().y),
            egui::vec2(18.0, 18.0),
        );
        let star_rect = Rect::from_min_max(
            egui::pos2(rect.right() - 30.0, rect.top()),
            rect.right_bottom(),
        );
        let title_rect = Rect::from_min_max(
            egui::pos2(checkbox_rect.right() + 7.0, rect.top()),
            egui::pos2(star_rect.left(), rect.bottom()),
        );
        let checkbox = ui.interact(checkbox_rect, id.with("checkbox"), Sense::click());
        let star = ui.interact(star_rect, id.with("star"), Sense::click());
        let title = ui.interact(title_rect, id.with("title"), Sense::click_and_drag());
        title
            .clone()
            .on_hover_cursor(egui::CursorIcon::Grab)
            .dnd_set_drag_payload(DragPayload::Task(task.id.clone()));
        if title.dragged() {
            egui::DragAndDrop::set_payload(ui.ctx(), DragPayload::Task(task.id.clone()));
        }
        let selected = self.selected_task.as_deref() == Some(task.id.as_str());
        let hovered = checkbox.hovered() || star.hovered() || title.hovered();
        let painter = ui.painter();

        painter.rect_filled(
            rect.translate(egui::vec2(0.0, 1.0)),
            3,
            Color32::from_rgba_unmultiplied(10, 29, 35, if task.completed { 20 } else { 48 }),
        );
        let row_fill = if task.completed {
            if hovered {
                Color32::from_rgba_unmultiplied(235, 237, 236, 248)
            } else {
                Color32::from_rgba_unmultiplied(220, 224, 224, 244)
            }
        } else if hovered {
            Color32::from_rgba_unmultiplied(255, 255, 255, 252)
        } else {
            theme::PAPER
        };
        painter.rect(
            rect,
            3,
            row_fill,
            Stroke::new(
                if selected { 1.5 } else { 1.0 },
                if selected {
                    Color32::from_rgb(55, 143, 187)
                } else {
                    Color32::from_rgba_unmultiplied(43, 55, 59, 60)
                },
            ),
            StrokeKind::Inside,
        );
        if title.dragged() {
            painter.rect_stroke(
                rect.shrink(1.0),
                3,
                Stroke::new(2.0, theme::BLUE),
                StrokeKind::Inside,
            );
        }

        paint_checkbox(painter, checkbox_rect, task.completed, checkbox.hovered());
        if task.starred && !task.completed {
            painter.rect_filled(star_rect, 0, theme::STAR_RED);
        }
        paint_star(
            painter,
            star_rect.center(),
            7.0,
            if task.completed {
                theme::FAINT
            } else if task.starred {
                Color32::WHITE
            } else if star.hovered() {
                Color32::from_rgb(142, 153, 158)
            } else {
                theme::FAINT
            },
        );

        let title_color = if task.completed {
            Color32::from_rgb(133, 141, 144)
        } else {
            theme::INK
        };
        painter.text(
            egui::pos2(title_rect.left() + 4.0, rect.center().y),
            Align2::LEFT_CENTER,
            &task.title,
            FontId::proportional(14.0),
            title_color,
        );
        if let Some(due_date) = &task.due_date {
            painter.text(
                egui::pos2(star_rect.left() - 10.0, rect.center().y),
                Align2::RIGHT_CENTER,
                friendly_due_date(due_date),
                FontId::proportional(11.0),
                if task.completed {
                    theme::FAINT
                } else {
                    theme::DUE_BLUE
                },
            );
        }

        if let Some(payload) = title.dnd_hover_payload::<DragPayload>()
            && let DragPayload::Task(source_id) = payload.as_ref()
            && source_id != &task.id
        {
            let after = ui
                .ctx()
                .pointer_hover_pos()
                .is_some_and(|position| position.y >= rect.center().y);
            let y = if after { rect.bottom() } else { rect.top() };
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 5.0, y),
                    egui::pos2(rect.right() - 5.0, y),
                ],
                Stroke::new(2.5, theme::BLUE),
            );
        }
        let dropped = title.dnd_release_payload::<DragPayload>();

        if checkbox.clicked() {
            let id = task.id.clone();
            let completed = !task.completed;
            self.mutate_task(&id, |todo| {
                todo.completed = completed;
                todo.touch();
            });
            if completed && self.navigation != Navigation::Completed {
                self.selected_task = None;
            }
        } else if star.clicked() {
            let id = task.id.clone();
            self.mutate_task(&id, |todo| {
                todo.starred = !todo.starred;
                todo.touch();
            });
        } else if title.clicked() {
            self.selected_task = Some(task.id.clone());
            self.new_subtask.clear();
        }
        if let Some(payload) = dropped
            && let DragPayload::Task(source_id) = payload.as_ref()
        {
            let after = ui
                .ctx()
                .pointer_hover_pos()
                .is_some_and(|position| position.y >= rect.center().y);
            self.reorder_task(source_id, &task.id, after);
        }
        rect
    }

    fn details_panel(&mut self, ui: &mut Ui) {
        let Some(task) = self
            .selected_task
            .as_ref()
            .and_then(|id| self.snapshot.tasks.iter().find(|task| &task.id == id))
            .cloned()
        else {
            return;
        };

        Frame::new()
            .fill(Color32::from_rgb(248, 247, 242))
            .stroke(Stroke::NONE)
            .corner_radius(4)
            .shadow(egui::Shadow {
                offset: [-2, 2],
                blur: 12,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(24, 14, 8, 55),
            })
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        self.task_details(ui, &task);
                    });
            });
    }

    fn task_details(&mut self, ui: &mut Ui, task: &Todo) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("TASK DETAILS")
                    .size(11.0)
                    .strong()
                    .color(theme::INK),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(egui::Button::new(RichText::new("×").size(21.0)).frame(false))
                    .clicked()
                {
                    self.selected_task = None;
                    self.new_subtask.clear();
                }
            });
        });
        ui.add_space(3.0);

        let mut title = task.title.clone();
        let title_response = ui.add_sized(
            [ui.available_width(), 38.0],
            TextEdit::singleline(&mut title)
                .id_salt(("task_title", task.id.as_str()))
                .font(FontId::proportional(17.0))
                .background_color(Color32::WHITE)
                .vertical_align(Align::Center)
                .margin(Margin::symmetric(9, 0)),
        );
        if title_response.changed() && !title.trim().is_empty() {
            self.mutate_task(&task.id, |todo| {
                todo.title = title;
                todo.touch();
            });
        }
        ui.add_space(3.0);

        if detail_star_button(ui, task.starred).clicked() {
            self.mutate_task(&task.id, |todo| {
                todo.starred = !todo.starred;
                todo.touch();
            });
        }
        ui.add_space(6.0);

        section_label(ui, "DUE DATE");
        let today = today_string();
        let tomorrow = tomorrow_string();
        let next_week = week_end_string();
        ui.horizontal_wrapped(|ui| {
            if date_chip(
                ui,
                "Today",
                task.due_date.as_deref() == Some(today.as_str()),
            )
            .clicked()
            {
                self.set_due_date(&task.id, Some(today.clone()));
            }
            if date_chip(
                ui,
                "Tomorrow",
                task.due_date.as_deref() == Some(tomorrow.as_str()),
            )
            .clicked()
            {
                self.set_due_date(&task.id, Some(tomorrow.clone()));
            }
            if date_chip(
                ui,
                "+1 week",
                task.due_date.as_deref() == Some(next_week.as_str()),
            )
            .clicked()
            {
                self.set_due_date(&task.id, Some(next_week.clone()));
            }
            let mut selected_due = task.due_date.clone();
            let original_due = selected_due.clone();
            let calendar = detail_calendar_button(ui, selected_due.is_some()).on_hover_text(
                selected_due.as_deref().map_or_else(
                    || String::from("Choose a due date"),
                    |date| {
                        format!(
                            "Due {} — click to choose another date",
                            friendly_due_date(date)
                        )
                    },
                ),
            );
            quick_date_picker(
                &calendar,
                &mut selected_due,
                &mut self.detail_calendar_month,
            );
            if selected_due != original_due {
                self.set_due_date(&task.id, selected_due);
            }
            if ui
                .add(egui::Button::new(RichText::new("×").color(theme::MUTED)).frame(false))
                .clicked()
            {
                self.set_due_date(&task.id, None);
            }
        });
        ui.add_space(7.0);

        section_label(ui, "NOTE");
        let mut note = task.note.clone();
        let note_response = ui.add_sized(
            [ui.available_width(), 72.0],
            TextEdit::multiline(&mut note)
                .id_salt(("task_note", task.id.as_str()))
                .hint_text("Add a note…")
                .background_color(Color32::WHITE)
                .desired_rows(3)
                .margin(Margin::same(8)),
        );
        if note_response.changed() {
            self.mutate_task(&task.id, |todo| {
                todo.note = note;
                todo.touch();
            });
        }
        ui.add_space(7.0);

        section_label(ui, "SUBTASKS");
        let subtasks: Vec<_> = self
            .snapshot
            .subtasks
            .iter()
            .filter(|subtask| subtask.task_id == task.id)
            .cloned()
            .collect();
        for subtask in subtasks {
            self.subtask_row(ui, &subtask);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let width = (ui.available_width() - 40.0).max(80.0);
            let response = ui.add_sized(
                [width, 34.0],
                TextEdit::singleline(&mut self.new_subtask)
                    .id_salt(("new_subtask", task.id.as_str()))
                    .hint_text("Add a subtask…")
                    .font(FontId::proportional(13.0))
                    .background_color(Color32::WHITE)
                    .vertical_align(Align::Center)
                    .margin(Margin::symmetric(8, 0)),
            );
            let add = ui.add_sized(
                [34.0, 34.0],
                egui::Button::new(RichText::new("+").size(18.0).color(Color32::WHITE))
                    .fill(theme::BLUE)
                    .corner_radius(4),
            );
            if add.clicked()
                || (response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)))
            {
                self.create_subtask(&task.id);
            }
        });

        ui.add_space(16.0);
        if ui
            .add(
                egui::Button::new(
                    RichText::new("Delete task").color(Color32::from_rgb(166, 42, 34)),
                )
                .frame(false),
            )
            .clicked()
        {
            self.delete_task(&task.id);
        }
    }

    fn subtask_row(&mut self, ui: &mut Ui, subtask: &Subtask) {
        Frame::new()
            .fill(if subtask.completed {
                Color32::from_rgb(226, 227, 224)
            } else {
                Color32::WHITE
            })
            .stroke(Stroke::new(
                1.0,
                if subtask.completed {
                    Color32::from_rgb(198, 201, 199)
                } else {
                    Color32::from_rgb(211, 208, 199)
                },
            ))
            .corner_radius(3)
            .inner_margin(Margin::symmetric(7, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut completed = subtask.completed;
                    let checkbox = ui
                        .scope(|ui| {
                            if completed {
                                ui.visuals_mut().selection.bg_fill =
                                    Color32::from_rgb(150, 157, 158);
                            }
                            ui.checkbox(&mut completed, "")
                        })
                        .inner;
                    if checkbox.changed()
                        && let Some(index) = self
                            .snapshot
                            .subtasks
                            .iter()
                            .position(|item| item.id == subtask.id)
                    {
                        self.snapshot.subtasks[index].completed = completed;
                        let changed = self.snapshot.subtasks[index].clone();
                        if let Err(error) = self.storage.save_subtask(&changed) {
                            self.error = Some(error.to_string());
                        }
                    }
                    ui.label(
                        RichText::new(&subtask.title)
                            .size(13.0)
                            .color(if completed {
                                Color32::from_rgb(137, 143, 143)
                            } else {
                                theme::INK
                            }),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new("×").color(theme::MUTED))
                                    .frame(false),
                            )
                            .clicked()
                        {
                            match self.storage.delete_subtask(&subtask.id) {
                                Ok(()) => {
                                    self.snapshot.subtasks.retain(|item| item.id != subtask.id);
                                }
                                Err(error) => self.error = Some(error.to_string()),
                            }
                        }
                    });
                });
            });
    }

    fn visible_tasks_owned(&self) -> Vec<Todo> {
        let query = self.search.trim().to_lowercase();
        let mut tasks: Vec<_> = self
            .snapshot
            .tasks
            .iter()
            .filter(|task| self.navigation.accepts(task, &self.snapshot))
            .filter(|task| {
                query.is_empty()
                    || task.title.to_lowercase().contains(&query)
                    || task.note.to_lowercase().contains(&query)
            })
            .collect();
        tasks.sort_by(sort_tasks);
        tasks.into_iter().cloned().collect()
    }

    fn count_for(&self, navigation: &Navigation) -> usize {
        self.snapshot
            .tasks
            .iter()
            .filter(|task| !task.completed && navigation.accepts(task, &self.snapshot))
            .count()
    }

    fn navigate(&mut self, navigation: Navigation) {
        self.navigation = navigation;
        self.background_choice = load_background_choice(&self.storage, &self.navigation);
        self.selected_task = None;
        self.renaming_list = false;
        self.quick_due = if self.navigation == Navigation::Today {
            Some(today_string())
        } else {
            None
        };
        self.quick_starred = self.navigation == Navigation::Starred;
        let encoded = encode_navigation(&self.navigation);
        if let Err(error) = self.storage.save_setting("selected_navigation", &encoded) {
            self.error = Some(error.to_string());
        }
    }

    fn begin_rename_list(&mut self, id: &str) {
        if let Some(list) = self.snapshot.lists.iter().find(|list| list.id == id) {
            self.rename_list.clone_from(&list.name);
            self.renaming_list = true;
            self.focus_rename_list = true;
        }
    }

    fn create_task(&mut self) {
        let title = self.new_task.trim();
        if title.is_empty() {
            return;
        }
        let Some(list_id) = self.target_list_id() else {
            self.error = Some(String::from("Create an Inbox before adding tasks."));
            return;
        };
        let mut task = Todo::new(&list_id, title, self.snapshot.next_task_position(&list_id));
        task.starred = self.quick_starred;
        task.due_date.clone_from(&self.quick_due);
        match self.storage.save_task(&task) {
            Ok(()) => {
                self.snapshot.tasks.push(task);
                self.new_task.clear();
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn create_list(&mut self) {
        let name = self.new_list.trim();
        if name.is_empty() {
            return;
        }
        let list = List::new(name, self.snapshot.next_list_position(), false);
        match self.storage.save_list(&list) {
            Ok(()) => {
                let navigation = Navigation::List(list.id.clone());
                self.snapshot.lists.push(list);
                self.new_list.clear();
                self.navigate(navigation);
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn create_subtask(&mut self, task_id: &str) {
        let title = self.new_subtask.trim();
        if title.is_empty() {
            return;
        }
        let subtask = Subtask::new(task_id, title, self.snapshot.next_subtask_position(task_id));
        match self.storage.save_subtask(&subtask) {
            Ok(()) => {
                self.snapshot.subtasks.push(subtask);
                self.new_subtask.clear();
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn save_list_name(&mut self) {
        let name = self.rename_list.trim();
        if name.is_empty() {
            return;
        }
        let Navigation::List(id) = &self.navigation else {
            return;
        };
        let Some(index) = self.snapshot.lists.iter().position(|list| &list.id == id) else {
            return;
        };
        let mut list = self.snapshot.lists[index].clone();
        list.name = name.to_owned();
        match self.storage.save_list(&list) {
            Ok(()) => {
                self.snapshot.lists[index] = list;
                self.renaming_list = false;
                self.focus_rename_list = false;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn handle_list_menu_action(&mut self, action: ListMenuAction) {
        match action {
            ListMenuAction::Rename(id) => {
                self.navigate(Navigation::List(id.clone()));
                self.begin_rename_list(&id);
            }
            ListMenuAction::Archive(id) => self.set_list_archived(&id, true),
            ListMenuAction::Restore(id) => self.set_list_archived(&id, false),
            ListMenuAction::Delete(id) => self.delete_list(&id),
        }
    }

    fn set_list_archived(&mut self, id: &str, archived: bool) {
        let Some(index) = self.snapshot.lists.iter().position(|list| list.id == id) else {
            return;
        };
        let previous = self.snapshot.lists[index].clone();
        self.snapshot.lists[index].archived = archived;
        let changed = self.snapshot.lists[index].clone();
        if let Err(error) = self.storage.save_list(&changed) {
            self.snapshot.lists[index] = previous;
            self.error = Some(error.to_string());
            return;
        }
        if archived && self.navigation == Navigation::List(id.to_owned()) {
            self.navigate(Navigation::Inbox);
        }
    }

    fn reorder_list(&mut self, source_id: &str, target_id: &str, after: bool) {
        let mut active_ids: Vec<_> = self
            .snapshot
            .lists
            .iter()
            .filter(|list| !list.is_inbox && !list.archived)
            .map(|list| list.id.clone())
            .collect();
        if !move_id(&mut active_ids, source_id, target_id, after) {
            return;
        }

        let archived_ids: Vec<_> = self
            .snapshot
            .lists
            .iter()
            .filter(|list| !list.is_inbox && list.archived)
            .map(|list| list.id.clone())
            .collect();
        let previous = self.snapshot.lists.clone();
        for (position, id) in active_ids.iter().chain(&archived_ids).enumerate() {
            if let Some(list) = self.snapshot.lists.iter_mut().find(|list| &list.id == id) {
                list.position = position as i64 + 1;
            }
        }
        let changed: Vec<_> = self
            .snapshot
            .lists
            .iter()
            .filter(|list| !list.is_inbox)
            .cloned()
            .collect();
        if let Err(error) = self.storage.save_list_positions(&changed) {
            self.snapshot.lists = previous;
            self.error = Some(error.to_string());
            return;
        }
        self.snapshot.lists.sort_by(|left, right| {
            left.position
                .cmp(&right.position)
                .then(left.name.cmp(&right.name))
        });
    }

    fn reorder_task(&mut self, source_id: &str, target_id: &str, after: bool) {
        let Some(source) = self
            .snapshot
            .tasks
            .iter()
            .find(|task| task.id == source_id)
            .cloned()
        else {
            return;
        };
        let Some(target) = self
            .snapshot
            .tasks
            .iter()
            .find(|task| task.id == target_id)
            .cloned()
        else {
            return;
        };
        if source.list_id != target.list_id || source.completed != target.completed {
            return;
        }

        let mut ordered: Vec<_> = self
            .snapshot
            .tasks
            .iter()
            .filter(|task| task.list_id == source.list_id && task.completed == source.completed)
            .collect();
        ordered.sort_by(|left, right| {
            left.position
                .cmp(&right.position)
                .then(left.created_at.cmp(&right.created_at))
        });
        let mut ids: Vec<_> = ordered.iter().map(|task| task.id.clone()).collect();
        if !move_id(&mut ids, source_id, target_id, after) {
            return;
        }

        let previous = self.snapshot.tasks.clone();
        let mut changed = Vec::with_capacity(ids.len());
        for (position, id) in ids.iter().enumerate() {
            if let Some(task) = self.snapshot.tasks.iter_mut().find(|task| &task.id == id) {
                task.position = position as i64;
                task.touch();
                changed.push(task.clone());
            }
        }
        if let Err(error) = self.storage.save_task_positions(&changed) {
            self.snapshot.tasks = previous;
            self.error = Some(error.to_string());
        }
    }

    fn move_task_to_list(&mut self, task_id: &str, destination_id: &str) {
        let destination_exists = self
            .snapshot
            .lists
            .iter()
            .any(|list| list.id == destination_id && (list.is_inbox || !list.archived));
        let Some(index) = self
            .snapshot
            .tasks
            .iter()
            .position(|task| task.id == task_id)
        else {
            return;
        };
        if !destination_exists || self.snapshot.tasks[index].list_id == destination_id {
            return;
        }

        let previous = self.snapshot.tasks[index].clone();
        let position = self.snapshot.next_task_position(destination_id);
        self.snapshot.tasks[index].list_id = destination_id.to_owned();
        self.snapshot.tasks[index].position = position;
        self.snapshot.tasks[index].touch();
        let changed = self.snapshot.tasks[index].clone();
        if let Err(error) = self.storage.save_task(&changed) {
            self.snapshot.tasks[index] = previous;
            self.error = Some(error.to_string());
            return;
        }
        if self.selected_task.as_deref() == Some(task_id) {
            self.selected_task = None;
        }
    }

    fn delete_list(&mut self, id: &str) {
        match self.storage.delete_list(id) {
            Ok(()) => {
                self.snapshot.lists.retain(|list| list.id != id);
                self.snapshot.tasks.retain(|task| task.list_id != id);
                self.snapshot.subtasks.retain(|subtask| {
                    self.snapshot
                        .tasks
                        .iter()
                        .any(|task| task.id == subtask.task_id)
                });
                if self.navigation == Navigation::List(id.to_owned()) {
                    self.navigate(Navigation::Inbox);
                }
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn delete_task(&mut self, id: &str) {
        match self.storage.delete_task(id) {
            Ok(()) => {
                self.snapshot.tasks.retain(|task| task.id != id);
                self.snapshot
                    .subtasks
                    .retain(|subtask| subtask.task_id != id);
                self.selected_task = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn set_due_date(&mut self, id: &str, due_date: Option<String>) {
        self.mutate_task(id, |task| {
            task.due_date = due_date;
            task.touch();
        });
    }

    fn mutate_task(&mut self, id: &str, mutation: impl FnOnce(&mut Todo)) {
        let Some(index) = self.snapshot.tasks.iter().position(|task| task.id == id) else {
            return;
        };
        let previous = self.snapshot.tasks[index].clone();
        mutation(&mut self.snapshot.tasks[index]);
        let changed = self.snapshot.tasks[index].clone();
        if let Err(error) = self.storage.save_task(&changed) {
            self.snapshot.tasks[index] = previous;
            self.error = Some(error.to_string());
        }
    }

    fn target_list_id(&self) -> Option<String> {
        match &self.navigation {
            Navigation::List(id) => Some(id.clone()),
            _ => self.snapshot.inbox_id().map(str::to_owned),
        }
    }
}

impl eframe::App for Mustardlist {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        if !self.unlocked {
            egui::CentralPanel::no_frame()
                .frame(Frame::new().fill(Color32::from_rgb(37, 91, 105)))
                .show(ui, |ui| self.auth_screen(ui));
            return;
        }

        self.handle_shortcuts(ui);

        egui::Panel::left("mustardlist_sidebar")
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(Frame::new().fill(theme::SIDEBAR))
            .show(ui, |ui| self.sidebar(ui));

        egui::CentralPanel::no_frame().show(ui, |ui| self.workspace(ui));
        self.change_password_window(ui.ctx());
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        Color32::from_rgb(37, 91, 105).to_normalized_gamma_f32()
    }
}

/// 绘制账户界面/修改密码窗口里的小号字段标题。
fn field_label(ui: &mut Ui, label: &str) {
    ui.label(
        RichText::new(label)
            .size(11.0)
            .strong()
            .color(Color32::from_rgb(82, 76, 71)),
    );
    ui.add_space(3.0);
}

/// 绘制带掩码的密码输入框，宽度铺满可用区域。
fn password_field(ui: &mut Ui, value: &mut String, id: &str, hint: &str) -> Response {
    ui.add(
        TextEdit::singleline(value)
            .id_salt(id)
            .password(true)
            .hint_text(hint)
            .font(FontId::proportional(13.0))
            .desired_width(f32::INFINITY)
            .vertical_align(Align::Center)
            .margin(Margin::symmetric(8, 6)),
    )
}

fn background_setting_key(navigation: &Navigation) -> String {
    format!("background:{}", encode_navigation(navigation))
}

fn load_background_choice(storage: &Storage, navigation: &Navigation) -> BackgroundChoice {
    storage
        .load_setting(&background_setting_key(navigation))
        .ok()
        .flatten()
        .as_deref()
        .and_then(BackgroundChoice::from_id)
        .unwrap_or(BackgroundChoice::Canal)
}

fn load_backgrounds(context: &egui::Context) -> BackgroundTextures {
    BackgroundTextures {
        canal: load_photo_background(
            context,
            "mustardlist-canal-background",
            include_bytes!("../assets/canal-background.png"),
        ),
        summer: load_photo_background(
            context,
            "mustardlist-summer-background",
            include_bytes!("../assets/background-summer.png"),
        ),
        golden_afternoon: load_photo_background(
            context,
            "mustardlist-golden-afternoon-background",
            include_bytes!("../assets/background-golden-afternoon.png"),
        ),
        work_area: load_photo_background(
            context,
            "mustardlist-work-area-background",
            include_bytes!("../assets/background-work-area.png"),
        ),
        paris_night: load_photo_background(
            context,
            "mustardlist-paris-night-background",
            include_bytes!("../assets/background-paris-night.png"),
        ),
        beach_sunset: load_photo_background(
            context,
            "mustardlist-beach-sunset-background",
            include_bytes!("../assets/background-beach-sunset.png"),
        ),
        snow_forest: load_photo_background(
            context,
            "mustardlist-snow-forest-background",
            include_bytes!("../assets/background-snow-forest.png"),
        ),
        retro_desktop: load_photo_background(
            context,
            "mustardlist-retro-desktop-background",
            include_bytes!("../assets/background-retro-desktop.png"),
        ),
        golden_gate: load_photo_background(
            context,
            "mustardlist-golden-gate-background",
            include_bytes!("../assets/background-golden-gate.png"),
        ),
        pale_blue_dot_space: load_photo_background(
            context,
            "mustardlist-pale-blue-dot-space-background",
            include_bytes!("../assets/background-pale-blue-dot-space.png"),
        ),
    }
}

fn load_photo_background(
    context: &egui::Context,
    name: &'static str,
    bytes: &[u8],
) -> PhotoBackground {
    let decoded = image::load_from_memory(bytes)
        .unwrap_or_else(|error| panic!("the bundled {name} must be a valid image: {error}"))
        .to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    PhotoBackground {
        texture: context.load_texture(name, color_image, TextureOptions::LINEAR),
        size: egui::vec2(size[0] as f32, size[1] as f32),
    }
}

fn paint_background(ui: &Ui, backgrounds: &BackgroundTextures, choice: BackgroundChoice) {
    if let Some((top, bottom)) = choice.gradient() {
        paint_gradient_rect(ui.painter(), ui.max_rect(), top, bottom);
        return;
    }

    let background = photo_background(backgrounds, choice);
    paint_cover_image_rect(
        ui.painter(),
        ui.max_rect(),
        &background.texture,
        background.size,
    );
}

fn background_gear_button(ui: &mut Ui) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), Sense::click());
    let radius = if response.hovered() { 8.0 } else { 7.0 };
    paint_gear(
        ui.painter(),
        rect.center() + egui::vec2(0.8, 1.2),
        radius,
        Color32::from_black_alpha(52),
    );
    paint_gear(
        ui.painter(),
        rect.center(),
        radius,
        if response.hovered() {
            Color32::from_white_alpha(190)
        } else {
            Color32::from_white_alpha(145)
        },
    );
    response
}

fn paint_gear(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    let mut points = Vec::with_capacity(32);
    for index in 0..32 {
        let tooth_radius = if matches!(index % 4, 1 | 2) {
            radius
        } else {
            radius * 0.74
        };
        let angle = -FRAC_PI_2 + index as f32 * PI / 16.0;
        points.push(center + egui::vec2(angle.cos(), angle.sin()) * tooth_radius);
    }
    painter.add(Shape::closed_line(points, Stroke::new(1.65, color)));
    painter.circle_stroke(center, radius * 0.3, Stroke::new(1.65, color));
}

fn background_thumbnail(
    ui: &mut Ui,
    backgrounds: &BackgroundTextures,
    choice: BackgroundChoice,
    selected: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(54.0, 54.0), Sense::click());
    if let Some((top, bottom)) = choice.gradient() {
        paint_gradient_rect(ui.painter(), rect, top, bottom);
    } else {
        let background = photo_background(backgrounds, choice);
        paint_cover_image_rect(ui.painter(), rect, &background.texture, background.size);
    }

    let stroke = if selected {
        Stroke::new(3.0, theme::BLUE)
    } else if response.hovered() {
        Stroke::new(2.0, Color32::from_rgb(92, 132, 150))
    } else {
        Stroke::new(1.0, Color32::from_rgb(155, 162, 164))
    };
    ui.painter()
        .rect_stroke(rect, 1, stroke, StrokeKind::Inside);
    response.on_hover_text(choice.label())
}

fn photo_background(
    backgrounds: &BackgroundTextures,
    choice: BackgroundChoice,
) -> &PhotoBackground {
    match choice {
        BackgroundChoice::Canal => &backgrounds.canal,
        BackgroundChoice::Summer => &backgrounds.summer,
        BackgroundChoice::GoldenAfternoon => &backgrounds.golden_afternoon,
        BackgroundChoice::WorkArea => &backgrounds.work_area,
        BackgroundChoice::ParisNight => &backgrounds.paris_night,
        BackgroundChoice::BeachSunset => &backgrounds.beach_sunset,
        BackgroundChoice::SnowForest => &backgrounds.snow_forest,
        BackgroundChoice::RetroDesktop => &backgrounds.retro_desktop,
        BackgroundChoice::GoldenGate => &backgrounds.golden_gate,
        BackgroundChoice::PaleBlueDotSpace => &backgrounds.pale_blue_dot_space,
        _ => unreachable!("only photographic choices have a texture"),
    }
}

fn paint_gradient_rect(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

fn paint_cover_image_rect(
    painter: &egui::Painter,
    rect: Rect,
    texture: &TextureHandle,
    image_size: Vec2,
) {
    let image_aspect = image_size.x / image_size.y;
    let rect_aspect = rect.width() / rect.height().max(1.0);
    let uv = if rect_aspect > image_aspect {
        let visible_height = image_aspect / rect_aspect;
        let top = (1.0 - visible_height) * 0.5;
        Rect::from_min_max(egui::pos2(0.0, top), egui::pos2(1.0, top + visible_height))
    } else {
        let visible_width = rect_aspect / image_aspect;
        let left = (1.0 - visible_width) * 0.5;
        Rect::from_min_max(egui::pos2(left, 0.0), egui::pos2(left + visible_width, 1.0))
    };
    painter.image(texture.id(), rect, uv, Color32::WHITE);
}

fn sidebar_nav_row(
    ui: &mut Ui,
    icon: NavIcon,
    label: &str,
    count: usize,
    selected: bool,
    draggable: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), SIDEBAR_ROW_HEIGHT),
        if draggable {
            Sense::click_and_drag()
        } else {
            Sense::click()
        },
    );
    let painter = ui.painter();
    let foreground = if selected { Color32::WHITE } else { theme::INK };
    let icon_color = if selected {
        Color32::WHITE
    } else {
        theme::FAINT
    };
    if selected {
        painter.rect_filled(rect, 0, theme::SELECTED_BLUE);
        painter.rect_filled(
            Rect::from_min_max(rect.min, egui::pos2(rect.right(), rect.center().y)),
            0,
            Color32::from_rgba_unmultiplied(112, 194, 224, 38),
        );
    } else if response.hovered() {
        painter.rect_filled(rect, 0, Color32::from_rgb(231, 234, 235));
    }
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, Color32::from_rgb(220, 222, 223)),
    );

    let icon_rect = Rect::from_center_size(
        egui::pos2(rect.left() + 20.0, rect.center().y),
        egui::vec2(18.0, 18.0),
    );
    paint_nav_icon(painter, icon_rect, icon, icon_color);
    painter.text(
        egui::pos2(rect.left() + 36.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        foreground,
    );
    if count > 0 {
        painter.text(
            egui::pos2(rect.right() - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            count.to_string(),
            FontId::proportional(11.0),
            if selected {
                Color32::WHITE
            } else {
                theme::MUTED
            },
        );
    }
    response
}

fn paint_nav_icon(painter: &egui::Painter, rect: Rect, icon: NavIcon, color: Color32) {
    match icon {
        NavIcon::Inbox => {
            painter.rect_stroke(
                rect.shrink(3.0),
                1,
                Stroke::new(1.5, color),
                StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 3.0, rect.center().y),
                    egui::pos2(rect.right() - 3.0, rect.center().y),
                ],
                Stroke::new(1.5, color),
            );
        }
        NavIcon::Star => paint_star(painter, rect.center(), 7.0, color),
        NavIcon::Today => {
            let calendar = rect.shrink(2.5);
            painter.rect_stroke(calendar, 1, Stroke::new(1.4, color), StrokeKind::Inside);
            painter.line_segment(
                [
                    egui::pos2(calendar.left(), calendar.top() + 4.0),
                    egui::pos2(calendar.right(), calendar.top() + 4.0),
                ],
                Stroke::new(1.4, color),
            );
            painter.text(
                calendar.center() + egui::vec2(0.0, 1.5),
                Align2::CENTER_CENTER,
                "3",
                FontId::proportional(8.0),
                color,
            );
        }
        NavIcon::List => {
            for offset in [-4.5, 0.0, 4.5] {
                painter.line_segment(
                    [
                        egui::pos2(rect.left() + 2.0, rect.center().y + offset),
                        egui::pos2(rect.right() - 2.0, rect.center().y + offset),
                    ],
                    Stroke::new(1.5, color),
                );
            }
        }
    }
}

fn quick_calendar_button(ui: &mut Ui, active: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 3, Color32::from_white_alpha(20));
    }
    let color = if active {
        Color32::from_rgb(139, 208, 239)
    } else {
        Color32::from_white_alpha(155)
    };
    paint_nav_icon(ui.painter(), rect.shrink(7.0), NavIcon::Today, color);
    response
}

fn detail_calendar_button(ui: &mut Ui, active: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 4, Color32::from_rgb(239, 235, 224));
    }
    paint_nav_icon(
        ui.painter(),
        rect.shrink(6.0),
        NavIcon::Today,
        if active {
            theme::DUE_BLUE
        } else {
            theme::MUTED
        },
    );
    response
}

fn quick_date_picker(button: &Response, selected: &mut Option<String>, display_month: &mut Date) {
    if button.clicked() {
        let reference = selected
            .as_deref()
            .and_then(parse_iso_date)
            .unwrap_or_else(today_date);
        *display_month = month_start(reference);
    }

    Popup::menu(button)
        .id(button.id.with("date_picker"))
        .width(252.0)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_min_width(238.0);
            ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);

            ui.horizontal(|ui| {
                let center_width = (ui.available_width() - 66.0).max(80.0);
                if ui.add_sized([28.0, 26.0], egui::Button::new("‹")).clicked() {
                    *display_month = shift_month(*display_month, -1);
                }
                ui.allocate_ui_with_layout(
                    egui::vec2(center_width, 26.0),
                    Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                display_month.month(),
                                display_month.year()
                            ))
                            .size(13.0)
                            .strong()
                            .color(theme::INK),
                        );
                    },
                );
                if ui.add_sized([28.0, 26.0], egui::Button::new("›")).clicked() {
                    *display_month = shift_month(*display_month, 1);
                }
            });

            let today = today_string();
            let tomorrow = tomorrow_string();
            let next_week = week_end_string();
            let mut chosen = None;
            ui.horizontal(|ui| {
                for (label, value) in [
                    ("Today", &today),
                    ("Tomorrow", &tomorrow),
                    ("+1 week", &next_week),
                ] {
                    let active = selected.as_deref() == Some(value.as_str());
                    if ui
                        .add_sized(
                            [74.0, 27.0],
                            egui::Button::new(RichText::new(label).size(11.0)).selected(active),
                        )
                        .clicked()
                    {
                        chosen = Some(value.clone());
                    }
                }
            });
            ui.separator();

            ui.columns(7, |columns| {
                for (column, label) in columns.iter_mut().zip(["M", "T", "W", "T", "F", "S", "S"]) {
                    column.vertical_centered(|ui| {
                        ui.label(RichText::new(label).size(10.0).strong().color(theme::MUTED));
                    });
                }
            });

            let leading_days = i64::from(display_month.weekday().number_from_monday() - 1);
            for week in 0..6 {
                ui.columns(7, |columns| {
                    for (day_index, column) in columns.iter_mut().enumerate() {
                        let offset = i64::from(week * 7 + day_index as i32) - leading_days;
                        let date = *display_month + Duration::days(offset);
                        let in_month = date.month() == display_month.month();
                        let value = date.to_string();
                        let is_selected = selected.as_deref() == Some(value.as_str());
                        column.vertical_centered(|ui| {
                            let text_color = if in_month { theme::INK } else { theme::FAINT };
                            let day = egui::Button::new(
                                RichText::new(date.day().to_string())
                                    .size(11.0)
                                    .color(text_color),
                            )
                            .selected(is_selected)
                            .frame(in_month || is_selected);
                            if ui.add_sized([27.0, 24.0], day).clicked() {
                                chosen = Some(value);
                            }
                        });
                    }
                });
            }

            if selected.is_some() {
                ui.separator();
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Clear due date")
                                .size(11.0)
                                .color(theme::MUTED),
                        )
                        .frame(false),
                    )
                    .clicked()
                {
                    *selected = None;
                    ui.close();
                }
            }

            if let Some(value) = chosen {
                *selected = Some(value);
                ui.close();
            }
        });
}

fn month_start(date: Date) -> Date {
    Date::from_calendar_date(date.year(), date.month(), 1)
        .expect("a date's year and month always form a valid first day")
}

fn shift_month(date: Date, offset: i32) -> Date {
    let absolute_month = date.year() * 12 + i32::from(date.month() as u8) - 1 + offset;
    let year = absolute_month.div_euclid(12);
    let month_number = absolute_month.rem_euclid(12) as u8 + 1;
    let month = Month::try_from(month_number).expect("month arithmetic stays within 1 through 12");
    Date::from_calendar_date(year, month, 1).expect("the first of a month is always valid")
}

fn parse_iso_date(value: &str) -> Option<Date> {
    let mut parts = value.split('-');
    let year = parts.next()?.parse().ok()?;
    let month = Month::try_from(parts.next()?.parse::<u8>().ok()?).ok()?;
    let day = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Date::from_calendar_date(year, month, day).ok()
}

fn quick_star_button(ui: &mut Ui, active: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 3, Color32::from_white_alpha(20));
    }
    paint_star(
        ui.painter(),
        rect.center(),
        7.5,
        if active {
            Color32::from_rgb(250, 207, 79)
        } else {
            Color32::from_white_alpha(155)
        },
    );
    response
}

fn detail_star_button(ui: &mut Ui, active: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(145.0, 28.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 4, Color32::from_rgb(239, 235, 224));
    }
    let color = if active {
        Color32::from_rgb(198, 137, 31)
    } else {
        theme::MUTED
    };
    paint_star(
        ui.painter(),
        egui::pos2(rect.left() + 10.0, rect.center().y),
        6.5,
        color,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 23.0, rect.center().y),
        Align2::LEFT_CENTER,
        if active { "Starred" } else { "Add to starred" },
        FontId::proportional(13.0),
        color,
    );
    response
}

fn date_chip(ui: &mut Ui, label: &str, selected: bool) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(if selected {
            theme::DUE_BLUE
        } else {
            theme::INK
        }))
        .selected(selected)
        .corner_radius(4),
    )
}

fn section_label(ui: &mut Ui, label: &str) {
    ui.label(
        RichText::new(label)
            .size(11.0)
            .strong()
            .color(Color32::from_rgb(82, 76, 71)),
    );
}

fn paint_checkbox(painter: &egui::Painter, rect: Rect, checked: bool, hovered: bool) {
    painter.rect(
        rect.shrink(1.0),
        2,
        if checked {
            Color32::from_rgb(150, 157, 158)
        } else {
            Color32::from_rgb(246, 246, 242)
        },
        Stroke::new(
            if hovered { 1.5 } else { 1.0 },
            if checked {
                Color32::from_rgb(124, 132, 134)
            } else {
                Color32::from_rgb(168, 170, 168)
            },
        ),
        StrokeKind::Inside,
    );
    if checked {
        paint_checkmark(painter, rect.shrink(3.5), Color32::WHITE, 1.7);
    }
}

fn paint_checkmark(painter: &egui::Painter, rect: Rect, color: Color32, width: f32) {
    painter.line_segment(
        [
            egui::pos2(rect.left(), rect.center().y),
            egui::pos2(rect.center().x - 1.0, rect.bottom()),
        ],
        Stroke::new(width, color),
    );
    painter.line_segment(
        [
            egui::pos2(rect.center().x - 1.0, rect.bottom()),
            egui::pos2(rect.right(), rect.top()),
        ],
        Stroke::new(width, color),
    );
}

fn paint_star(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    let inner = radius * 0.44;
    let mut inner_points = Vec::with_capacity(5);

    for index in 0..5 {
        let outer_angle = -FRAC_PI_2 + index as f32 * 2.0 * PI / 5.0;
        let inner_angle = outer_angle + PI / 5.0;
        inner_points.push(center + egui::vec2(inner_angle.cos(), inner_angle.sin()) * inner);
    }
    painter.add(Shape::convex_polygon(inner_points, color, Stroke::NONE));

    for index in 0..5 {
        let outer_angle = -FRAC_PI_2 + index as f32 * 2.0 * PI / 5.0;
        let before_angle = outer_angle - PI / 5.0;
        let after_angle = outer_angle + PI / 5.0;
        let before = center + egui::vec2(before_angle.cos(), before_angle.sin()) * inner;
        let tip = center + egui::vec2(outer_angle.cos(), outer_angle.sin()) * radius;
        let after = center + egui::vec2(after_angle.cos(), after_angle.sin()) * inner;
        painter.add(Shape::convex_polygon(
            vec![before, tip, after],
            color,
            Stroke::NONE,
        ));
    }
}

fn paint_search(painter: &egui::Painter, center: Pos2, color: Color32) {
    painter.circle_stroke(center - egui::vec2(1.5, 1.5), 4.0, Stroke::new(1.2, color));
    painter.line_segment(
        [center + egui::vec2(1.5, 1.5), center + egui::vec2(5.0, 5.0)],
        Stroke::new(1.2, color),
    );
}

fn move_id(ids: &mut Vec<String>, source_id: &str, target_id: &str, after: bool) -> bool {
    if source_id == target_id {
        return false;
    }
    let Some(source_index) = ids.iter().position(|id| id == source_id) else {
        return false;
    };
    let source = ids.remove(source_index);
    let Some(target_index) = ids.iter().position(|id| id == target_id) else {
        ids.insert(source_index, source);
        return false;
    };
    let insertion_index = target_index + usize::from(after);
    ids.insert(insertion_index, source);
    true
}

fn encode_navigation(navigation: &Navigation) -> String {
    match navigation {
        Navigation::Inbox => String::from("inbox"),
        Navigation::Starred => String::from("starred"),
        Navigation::Today => String::from("today"),
        Navigation::Completed => String::from("completed"),
        Navigation::List(id) => format!("list:{id}"),
    }
}

fn decode_navigation(value: &str, snapshot: &Snapshot) -> Option<Navigation> {
    match value {
        "inbox" => Some(Navigation::Inbox),
        "starred" => Some(Navigation::Starred),
        "today" => Some(Navigation::Today),
        "completed" => None,
        _ => value.strip_prefix("list:").and_then(|id| {
            snapshot
                .lists
                .iter()
                .any(|list| list.id == id)
                .then(|| Navigation::List(id.to_owned()))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_setting_round_trips() {
        let data = Snapshot {
            lists: vec![List::new("Inbox", 0, true), List::new("Work", 1, false)],
            ..Snapshot::default()
        };
        let work = Navigation::List(data.lists[1].id.clone());

        assert_eq!(
            decode_navigation(&encode_navigation(&work), &data),
            Some(work)
        );
        assert_eq!(decode_navigation("today", &data), Some(Navigation::Today));
        assert_eq!(decode_navigation("completed", &data), None);
    }

    #[test]
    fn calendar_parses_dates_and_moves_across_years() {
        let december = Date::from_calendar_date(2026, Month::December, 1).expect("valid date");
        let january = Date::from_calendar_date(2027, Month::January, 1).expect("valid date");

        assert_eq!(parse_iso_date("2026-08-10").map(Date::day), Some(10));
        assert_eq!(parse_iso_date("2026-02-30"), None);
        assert_eq!(shift_month(december, 1), january);
        assert_eq!(shift_month(january, -1), december);
    }

    #[test]
    fn background_ids_round_trip_and_are_unique() {
        let mut ids: Vec<_> = BackgroundChoice::ALL
            .into_iter()
            .map(BackgroundChoice::id)
            .collect();
        ids.sort_unstable();
        ids.dedup();

        assert_eq!(ids.len(), BackgroundChoice::ALL.len());
        for choice in BackgroundChoice::ALL {
            assert_eq!(BackgroundChoice::from_id(choice.id()), Some(choice));
        }
        assert_eq!(
            BackgroundChoice::from_id("japan-onsen-night"),
            Some(BackgroundChoice::SnowForest)
        );
        assert_eq!(
            BackgroundChoice::from_id("sf-startup"),
            Some(BackgroundChoice::GoldenGate)
        );
        assert_eq!(
            BackgroundChoice::from_id("pale-blue-dots"),
            Some(BackgroundChoice::PaleBlueDotSpace)
        );
        assert_eq!(BackgroundChoice::from_id("unknown"), None);
    }

    #[test]
    fn list_background_settings_use_a_navigation_specific_key() {
        let inbox = background_setting_key(&Navigation::Inbox);
        let first = background_setting_key(&Navigation::List(String::from("first")));
        let second = background_setting_key(&Navigation::List(String::from("second")));

        assert_ne!(inbox, first);
        assert_ne!(first, second);
        assert_eq!(first, "background:list:first");
    }

    #[test]
    fn drag_reordering_inserts_before_or_after_the_target() {
        let mut ids = vec![String::from("a"), String::from("b"), String::from("c")];
        assert!(move_id(&mut ids, "c", "a", false));
        assert_eq!(ids, ["c", "a", "b"]);

        assert!(move_id(&mut ids, "c", "b", true));
        assert_eq!(ids, ["a", "b", "c"]);
        assert!(!move_id(&mut ids, "a", "a", false));
    }

    #[test]
    fn egui_drag_payload_reaches_a_drop_target() {
        let context = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(200.0, 120.0));
        let source_rect = Rect::from_min_max(egui::pos2(10.0, 10.0), egui::pos2(190.0, 45.0));
        let target_rect = Rect::from_min_max(egui::pos2(10.0, 65.0), egui::pos2(190.0, 100.0));
        let source_pos = source_rect.center();
        let target_pos = target_rect.center();

        let render = |ui: &mut Ui, dropped: &mut Option<DragPayload>| {
            let source = ui.interact(source_rect, Id::new("drag_source"), Sense::drag());
            source.dnd_set_drag_payload(DragPayload::Task(String::from("task")));
            if source.dragged() {
                egui::DragAndDrop::set_payload(ui.ctx(), DragPayload::Task(String::from("task")));
            }
            let target = ui.interact(target_rect, Id::new("drop_target"), Sense::hover());
            *dropped = target
                .dnd_release_payload::<DragPayload>()
                .map(|payload| payload.as_ref().clone());
        };

        let mut dropped = None;
        context
            .run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..egui::RawInput::default()
                },
                |ui| render(ui, &mut dropped),
            )
            .drop_without_applying_deltas();
        context
            .run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events: vec![
                        egui::Event::PointerMoved(source_pos),
                        egui::Event::PointerButton {
                            pos: source_pos,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..egui::RawInput::default()
                },
                |ui| render(ui, &mut dropped),
            )
            .drop_without_applying_deltas();
        context
            .run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events: vec![egui::Event::PointerMoved(target_pos)],
                    ..egui::RawInput::default()
                },
                |ui| render(ui, &mut dropped),
            )
            .drop_without_applying_deltas();
        context
            .run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events: vec![egui::Event::PointerButton {
                        pos: target_pos,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: egui::Modifiers::NONE,
                    }],
                    ..egui::RawInput::default()
                },
                |ui| render(ui, &mut dropped),
            )
            .drop_without_applying_deltas();

        assert_eq!(dropped, Some(DragPayload::Task(String::from("task"))));
    }

    #[test]
    fn enter_submits_a_single_line_field_after_it_surrenders_focus() {
        let context = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 120.0));
        let mut value = String::from("New task");

        context
            .run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..egui::RawInput::default()
                },
                |ui| {
                    ui.add(TextEdit::singleline(&mut value).id_salt("submit_test"))
                        .request_focus();
                },
            )
            .drop_without_applying_deltas();

        let mut submitted = false;
        context
            .run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events: vec![egui::Event::Key {
                        key: Key::Enter,
                        physical_key: Some(Key::Enter),
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    }],
                    ..egui::RawInput::default()
                },
                |ui| {
                    let response = ui.add(TextEdit::singleline(&mut value).id_salt("submit_test"));
                    submitted =
                        response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
                },
            )
            .drop_without_applying_deltas();

        assert!(submitted);
    }
}
