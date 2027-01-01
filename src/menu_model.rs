use crate::settings::{Keybinds, Settings};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportType {
    TrafficStop,
    Impound,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Action {
    Send(String),
    SendKey(String),
    SendString(String),
    Delay(u64),
    Required(Vec<String>),
    SetSetting { setting: String, value: String },
    NavigateBack,
    Keybind { keybind_id: String },
    DeleteKeybind { keybind_id: String, is_builtin: bool },
    EditKeybind { keybind_id: String },
    AddKeybind,
    SettingsImportExport { action: String },
    About,
    AddDepartmentRadio,
    EditDepartmentRadio { call_id: String, is_builtin: bool },
    DeleteDepartmentRadio { call_id: String, is_builtin: bool },
    MdC { fields: Vec<String> },
    SettingList { setting: String, items: Vec<String> },
    ToggleSetting { setting: String },
    ToggleMenu { key: String },
    Generate { report_type: ReportType },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MenuItemKind {
    Submenu(Vec<MenuItem>),
    Action(Vec<Action>),
    Setting { setting: String },
    Toggle { setting: String },
    Colours { setting: String },
    Locations { setting: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuItem {
    pub icon: String,
    pub name: String,
    pub description: Option<String>,
    pub kind: MenuItemKind,
}

impl MenuItem {
    pub fn action(icon: impl Into<String>, name: impl Into<String>, actions: Vec<Action>) -> Self {
        Self {
            icon: icon.into(),
            name: name.into(),
            description: None,
            kind: MenuItemKind::Action(actions),
        }
    }

    pub fn submenu(icon: impl Into<String>, name: impl Into<String>, children: Vec<MenuItem>) -> Self {
        Self {
            icon: icon.into(),
            name: name.into(),
            description: None,
            kind: MenuItemKind::Submenu(children),
        }
    }

    pub fn setting(
        icon: impl Into<String>,
        name: impl Into<String>,
        setting: impl Into<String>,
        description: Option<String>,
    ) -> Self {
        Self {
            icon: icon.into(),
            name: name.into(),
            description,
            kind: MenuItemKind::Setting { setting: setting.into() },
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MenuModel {
    pub top_level: Vec<MenuItem>,
}

impl MenuModel {
    pub fn generate(settings: &Settings, keybinds: &Keybinds) -> Self {
        let mut top_level = Vec::new();

        // Duty
        let mut duty_menu = Vec::new();
        duty_menu.push(MenuItem::submenu(
            "fa-solid fa-car",
            "Start Watch Under Callsign",
            callsign_menu(settings, "start"),
        ));
        duty_menu.push(MenuItem::submenu(
            "fa-solid fa-car",
            "Change to Callsign",
            callsign_menu(settings, "change"),
        ));
        duty_menu.push(MenuItem::setting(
            "fa-solid fa-plus",
            "Unit to join",
            "joining_callsign",
            Some(settings.get_str("joining_callsign")),
        ));
        duty_menu.push(MenuItem::action(
            "fa-solid fa-add",
            format!("Join unit ({})", settings.get_str("joining_callsign")),
            join_unit_actions(settings),
        ));
        duty_menu.push(MenuItem::action(
            "fa-solid fa-stop",
            "Off Duty Civilian Clothes",
            vec![
                Action::Send("/melow turns off {their} body cam and takes it off, placing it back on the charging dock".to_string()),
                Action::Delay(4500),
                Action::Send("/melow takes off {their} uniform and changes back into {their} civilian clothing".to_string()),
            ],
        ));
        duty_menu.push(MenuItem::action(
            "fa-solid fa-stop",
            "End Watch",
            vec![
                Action::Required(vec!["badge".to_string(), "active_callsign".to_string()]),
                Action::Send(format!("/rlow {} end of watch", settings.get_str("badge"))),
                Action::Delay(1500),
                Action::Send("/disbandunit".to_string()),
                Action::Delay(1500),
                Action::Send("/leaveunit".to_string()),
                Action::SetSetting { setting: "active_callsign".to_string(), value: "".to_string() },
            ],
        ));
        top_level.push(MenuItem::submenu("fa-regular fa-id-badge", "Duty", duty_menu));

        // Callsigns
        let mut callsigns = Vec::new();
        callsigns.push(MenuItem::setting(
            "fa-solid fa-user-check",
            "Active Callsign",
            "active_callsign",
            Some(if settings.get_str("active_callsign").is_empty() { "not set".to_string() } else { settings.get_str("active_callsign") }),
        ));
        for i in 1..=10 {
            let key = format!("callsign_{}", i);
            let cs = settings.get_str(&key);
            callsigns.push(MenuItem::setting(
                i.to_string().as_str(),
                cs,
                key,
                None,
            ));
        }
        top_level.push(MenuItem::submenu("fa-solid fa-car", "Callsigns", callsigns));

        // DD
        let sib = settings.get_str("sib");
        let dd_menu = if sib == "sibrules" || sib == "rimmer" {
            menu_sib(settings)
        } else {
            vec![]
        };
        top_level.push(MenuItem::submenu("fa-solid fa-user-secret", "DD", dd_menu));

        // Procedure
        let mut procedure = Vec::new();
        procedure.push(MenuItem::submenu(
            "fa-solid fa-traffic-light",
            "10-55 Traffic Stop",
            menu_traffic_stop(settings),
        ));
        procedure.push(MenuItem::submenu(
            "fa-solid fa-ban",
            "10-66 Felony Stop",
            menu_felony_stop(),
        ));
        procedure.push(MenuItem::submenu(
            "fa-solid fa-wine-glass",
            "Breathalyzer",
            menu_breathalyzer(),
        ));
        procedure.push(MenuItem::submenu(
            "fa-solid fa-handcuffs",
            "Arrest",
            menu_arrest(),
        ));
        procedure.push(MenuItem::submenu(
            "fa-solid fa-link",
            "Impound",
            menu_impound(settings),
        ));
        top_level.push(MenuItem::submenu("fa-solid fa-handcuffs", "Procedure", procedure));

        // Scene Management
        top_level.push(MenuItem::submenu(
            "fa-solid fa-road-barrier",
            "Scene Management",
            menu_scene_management(),
        ));

        // BLS Kit
        top_level.push(menu_bls(settings));

        // Department Radio
        top_level.push(MenuItem::submenu(
            "fa-solid fa-walkie-talkie",
            "Department Radio",
            menu_department_radio(settings),
        ));

        // Utilities
        top_level.push(MenuItem::submenu(
            "fa-solid fa-terminal",
            "Utilities",
            menu_utilities(),
        ));

        // Flight
        top_level.push(MenuItem::submenu(
            "fa-solid fa-helicopter",
            "Flight",
            menu_flight(settings),
        ));

        // Hotkeys
        top_level.push(MenuItem::submenu(
            "fa-solid fa-keyboard",
            "Hotkeys",
            menu_hotkeys(settings, keybinds),
        ));

        let mut visibility_menu = Vec::new();
        for (label, key) in MAIN_MENU_KEYS {
            let enabled = menu_enabled(settings, key);
            let mut item = MenuItem::action(
                if enabled { "fa-solid fa-eye" } else { "fa-solid fa-eye-slash" },
                *label,
                vec![Action::ToggleMenu { key: key.to_string() }],
            );
            item.description = Some(if enabled { "ON - select to turn off".to_string() } else { "OFF - select to turn on".to_string() });
            visibility_menu.push(item);
        }
        top_level.push(MenuItem::submenu(
            "fa-solid fa-gear",
            "Settings",
            vec![
                {
                    let enabled = settings.get_bool_or("always_on_top", true);
                    let mut item = MenuItem::action(
                        "fa-solid fa-thumbtack",
                        "Always on Top",
                        vec![Action::ToggleSetting { setting: "always_on_top".to_string() }],
                    );
                    item.description = Some(if enabled {
                        "ON - select to turn off".to_string()
                    } else {
                        "OFF - select to turn on".to_string()
                    });
                    item
                },
                MenuItem::submenu(
                    "fa-solid fa-file-import",
                    "Import / Export Settings",
                    vec![
                        MenuItem::action(
                            "fa-solid fa-file-import",
                            "Load Settings Backup",
                            vec![Action::SettingsImportExport { action: "import".to_string() }],
                        ),
                        MenuItem::action(
                            "fa-solid fa-file-export",
                            "Save Settings Backup",
                            vec![Action::SettingsImportExport { action: "export".to_string() }],
                        ),
                    ],
                ),
                MenuItem::submenu(
                    "fa-solid fa-sliders",
                    "Main Menu Items",
                    visibility_menu,
                ),
            ],
        ));

        top_level.push(MenuItem::action(
            "fa-solid fa-circle-info",
            "About SD Tool",
            vec![Action::About],
        ));

        let mut filtered: Vec<MenuItem> = top_level
            .into_iter()
            .filter(|item| {
                if let Some((_, key)) = MAIN_MENU_KEYS.iter().find(|(label, _)| *label == item.name) {
                    menu_enabled(settings, key)
                } else {
                    true
                }
            })
            .collect();
        if let Some(pos) = filtered.iter().position(|item| item.name == "Settings") {
            let settings_item = filtered.remove(pos);
            filtered.push(settings_item);
        }

        Self { top_level: filtered }
    }
}

pub const MAIN_MENU_KEYS: &[(&str, &str)] = &[
    ("Duty", "duty"),
    ("Callsigns", "callsigns"),
    ("DD", "dd"),
    ("Procedure", "procedure"),
    ("Scene Management", "scene_management"),
    ("BLS Kit", "bls"),
    ("Department Radio", "department_radio"),
    ("Utilities", "utilities"),
    ("Flight", "flight"),
    ("Hotkeys", "hotkeys"),
];

pub fn menu_enabled(settings: &Settings, key: &str) -> bool {
    settings
        .get("menu_visibility")
        .and_then(|value| value.get(key))
        .and_then(|value| value.as_bool())
        != Some(false)
}

fn callsign_menu(settings: &Settings, mode: &str) -> Vec<MenuItem> {
    let mut items = Vec::new();
    for i in 1..=10 {
        let key = format!("callsign_{}", i);
        let cs = settings.get_str(&key);
        let actions = if mode == "start" {
            vec![
                Action::Required(vec!["badge".to_string(), key.clone()]),
                Action::SetSetting { setting: "active_callsign".to_string(), value: cs.clone() },
                Action::Send(format!("/rlow {} start of watch under {}", settings.get_str("badge"), cs)),
                Action::Delay(1500),
                Action::Send(format!("/createunit {}", cs)),
            ]
        } else {
            vec![
                Action::Required(vec!["active_callsign".to_string(), key.clone()]),
                Action::Send(format!("/rlow {} show me resuming watch under {}", settings.get_str("badge"), cs)),
                Action::Delay(1500),
                Action::Send(format!("/renameunit {}", cs)),
                Action::SetSetting { setting: "active_callsign".to_string(), value: cs.clone() },
            ]
        };
        items.push(MenuItem::action(
            i.to_string().as_str(),
            cs.clone(),
            actions,
        ));
    }
    items
}

fn join_unit_actions(settings: &Settings) -> Vec<Action> {
    let joining = settings.get_str("joining_callsign");
    let active = settings.get_str("active_callsign");
    let badge = settings.get_str("badge");
    vec![
        Action::Required(vec!["active_callsign".to_string(), "joining_callsign".to_string()]),
        Action::Send(format!("/rlow {} show me leaving unit {} and joining unit {}", badge, active, joining)),
        Action::Delay(1500),
        Action::Send("/disbandunit".to_string()),
        Action::Delay(1500),
        Action::Send("/leaveunit".to_string()),
        Action::Delay(1500),
        Action::Send(format!("/joinunit {}", joining)),
        Action::SetSetting { setting: "active_callsign".to_string(), value: joining },
    ]
}

fn menu_traffic_stop(settings: &Settings) -> Vec<MenuItem> {
    let mut m = Vec::new();
    m.push(MenuItem::action(
        "fa-solid fa-bullhorn",
        "Pull over to the side of the road",
        vec![Action::Send("/m Pull over to the side of the road in a safe place".to_string())],
    ));
    m.push(MenuItem::action(
        "fa-solid fa-bullhorn",
        "Engine off, remain seated",
        vec![Action::Send("/m Engine off, remain seated.".to_string())],
    ));
    m.push(MenuItem::setting(
        "fa-solid fa-spray-can",
        "Vehicle Colour",
        "traffic_stop_colour",
        Some(settings.get_str("traffic_stop_colour")),
    ));
    m.push(MenuItem::setting(
        "fa-solid fa-location-crosshairs",
        "Location",
        "traffic_stop_location",
        Some(settings.get_str("traffic_stop_location")),
    ));
    m.push(MenuItem::action(
        "fa-solid fa-keyboard",
        "MDC Import",
        vec![Action::MdC { fields: vec![
            "traffic_stop_ro".to_string(), "traffic_stop_vehicle".to_string(),
            "traffic_stop_plate".to_string(), "traffic_stop_vin".to_string(), "traffic_stop_ro_number".to_string(),
        ] }],
    ));
    m.push(MenuItem::action(
        "fa-solid fa-microphone",
        "Radio Call (10-55)",
        vec![
            Action::Required(vec![
                "active_callsign".to_string(),
                "traffic_stop_colour".to_string(),
                "traffic_stop_location".to_string(),
                "traffic_stop_ro".to_string(),
                "traffic_stop_vehicle".to_string(),
            ]),
            Action::Send(format!(
                "/rlow {} to dispatch, 10-55 of a {} {}, RO is {}, code 4 code 6 on {}",
                settings.get_str("active_callsign"),
                settings.get_str("traffic_stop_colour"),
                settings.get_str("traffic_stop_vehicle"),
                settings.get_str("traffic_stop_ro").replace('_', " "),
                settings.get_str("traffic_stop_location"),
            )),
        ],
    ));
    m.push(MenuItem::action(
        "fa-solid fa-keyboard",
        "Enter details into MDC",
        vec![Action::Send("/me opens the MDC, enters the drivers name, and begins to print a ticket".to_string())],
    ));
    m.push(MenuItem::setting(
        "fa-solid fa-person",
        "ID of the driver",
        "traffic_stop_id",
        Some(settings.get_str("traffic_stop_id")),
    ));

    let mut citation_menu = Vec::new();
    citation_menu.push(MenuItem::action(
        "WARN",
        "Verbal Warning",
        vec![
            Action::SetSetting { setting: "traffic_stop_citation".to_string(), value: "Verbal Warning".to_string() },
            Action::NavigateBack,
        ],
    ));
    citation_menu.push(MenuItem::action(
        "VC01",
        "Speeding 1st Degree",
        vec![
            Action::SetSetting { setting: "traffic_stop_citation".to_string(), value: "VC01 - Speeding 1st Degree".to_string() },
            Action::NavigateBack,
        ],
    ));
    citation_menu.push(MenuItem::action(
        "VC02",
        "Speeding 2nd Degree",
        vec![
            Action::SetSetting { setting: "traffic_stop_citation".to_string(), value: "VC02 - Speeding 2nd Degree".to_string() },
            Action::NavigateBack,
        ],
    ));
    citation_menu.push(MenuItem::action(
        "VC03",
        "Speeding 3rd Degree",
        vec![
            Action::SetSetting { setting: "traffic_stop_citation".to_string(), value: "VC03 - Speeding 3rd Degree".to_string() },
            Action::NavigateBack,
        ],
    ));
    m.push(MenuItem::submenu(
        "fa-solid fa-ticket",
        "Citation to issue",
        citation_menu,
    ));
    m
}

fn menu_felony_stop() -> Vec<MenuItem> {
    vec![
        MenuItem::action("1", "Pull the vehicle over!", vec![Action::Send("/m Pull the vehicle over!".to_string())]),
        MenuItem::action("2", "Engine off, remain seated", vec![Action::Send("/m Engine off, remain seated.".to_string())]),
        MenuItem::action("3", "Remove keys and throw them", vec![Action::Send("/m Driver, take your keys out of the ignition and toss them out of the window.".to_string())]),
        MenuItem::action("4", "Hands out the window, open the door", vec![Action::Send("/m Driver, place both hands outside of the window. Reach down and open the door with your right hand.".to_string())]),
        MenuItem::action("5", "Exit the vehicle, face away", vec![Action::Send("/m Driver, exit the vehicle slowly. No sudden movements and keep your hands in the air. Face away from us at all times.".to_string())]),
        MenuItem::action("6", "Lift shirt, turn around", vec![Action::Send("/m Grab your shirt by the neck, lift it high, and turn around a full 360 so we can see your waistline.".to_string())]),
        MenuItem::action("6.5", "/do Are any weapons visible?", vec![Action::Send("/do Are any weapons visible?".to_string())]),
        MenuItem::action("7", "Walk backwards to my voice", vec![Action::Send("/m Walk backwards towards my voice until you are told to stop.".to_string())]),
        MenuItem::action("8", "Stop where you are", vec![Action::Send("/m Stop! Get on your knees with your feet crossed, your hands behind your head and interlock your fingers.".to_string())]),
        MenuItem::action("9", "Occupants, hands out the vehicle", vec![Action::Send("/m Occupants of the vehicle, show us both of your hands out of the window.".to_string())]),
    ]
}

fn menu_breathalyzer() -> Vec<MenuItem> {
    vec![
        MenuItem::action("1", "Take breathalyzer from cruiser", vec![Action::Send("/me takes a breathalyzer kit from the cruiser and pops the white cap off".to_string())]),
        MenuItem::action("2", "Hold breathalyzer in drivers mouth", vec![Action::Send("/me holds the breathalyzer to your mouth".to_string())]),
        MenuItem::action("3", "Look at the reading", vec![Action::Send("/me examines the breathalyzer reading".to_string())]),
    ]
}

fn menu_arrest() -> Vec<MenuItem> {
    vec![
        MenuItem::action("1", "Attempt to cuff", vec![Action::Send("/melow grabs a pair of cuffs from {their} belt and attempts to put them around your wrists".to_string())]),
        MenuItem::action("2", "Attempt to hold cuffs", vec![Action::Send("/melow attempts to take hold of you by the cuffs".to_string())]),
        MenuItem::action("3", "Attempt to frisk", vec![Action::Send("/melow attempts to search you thoroughly from head to toe".to_string())]),
        MenuItem::action("4", "ID located?", vec![Action::Send("/dolow Did I find any ID during my search?".to_string())]),
        MenuItem::action("5", "Looks at the ID and puts it back", vec![Action::Send("/melow takes a look at your ID and then puts it back".to_string())]),
    ]
}

fn menu_impound(settings: &Settings) -> Vec<MenuItem> {
    let mut m = Vec::new();
    for i in 1..=13 {
        match i {
            1 => m.push(MenuItem::action("1", "Lower the bed, from the cabin", vec![Action::Send("/melow pulls a lever and lowers the bed to the ground".to_string())])),
            2 => m.push(MenuItem::action("2", "Fix the chains to the vehicle", vec![Action::Send("/melow connects the winch to the undercarriage of the vehicle".to_string())])),
            3 => m.push(MenuItem::action("3", "Pull in the vehicle (Ctrl+X)", vec![Action::Send("/melow presses a button and retracts the winch".to_string())])),
            4 => m.push(MenuItem::action("4", "Raise the bed, from the cabin", vec![Action::Send("/melow pushes a lever and raises the bed from the ground".to_string())])),
            5 => m.push(MenuItem::action("5", "Tie down the vehicle, on the bed", vec![Action::Send("/melow takes some clamps and ties down the vehicle to the bed".to_string())])),
            6 => m.push(MenuItem::action("6", "Release clamps from the vehicle", vec![Action::Send("/melow releases the clamps from the vehicle".to_string())])),
            7 => m.push(MenuItem::action("7", "Set tow position, then move forwards", vec![Action::Send("/towposition".to_string())])),
            8 => m.push(MenuItem::action("8", "Lower the bed, at impound, from cabin", vec![Action::Send("/melow pulls a lever and lowers the bed to the ground".to_string())])),
            9 => m.push(MenuItem::action("9", "Release the vehicle from the winch", vec![Action::Send("/melow presses a button and releases the winch".to_string())])),
            10 => m.push(MenuItem::action("10", "Un tow the vehicle, from cabin", vec![Action::Send("/untow".to_string())])),
            11 => m.push(MenuItem::action("11", "Un hook the vehicle from the winch", vec![Action::Send("/melow unhooks the winch from the undercarriage of the vehicle".to_string())])),
            12 => m.push(MenuItem::setting(
                "12",
                "Plate of the vehicle",
                "impound_vehicle_plate",
                Some(settings.get_str("impound_vehicle_plate")),
            )),
            13 => m.push(MenuItem::action("13", "Take a picture of the vehicle", vec![
                Action::Send("/record".to_string()),
                Action::Delay(1500),
                Action::Send("/melow takes a picture of the vehicle".to_string()),
                Action::Delay(1500),
                Action::Send("/record".to_string()),
                Action::Delay(1500),
                Action::Send("/time".to_string()),
                Action::Delay(1500),
                Action::SendKey("F1".to_string()),
            ])),
            _ => {}
        }
    }
    let mut impound_vehicle = Vec::new();
    impound_vehicle.push(MenuItem::action(
        "fa-solid fa-keyboard",
        "MDC Import",
        vec![Action::MdC { fields: vec![
            "impound_vehicle_owner".to_string(), "impound_vehicle_model".to_string(),
            "impound_vehicle_plate".to_string(), "impound_vehicle_vin".to_string(), "impound_vehicle_owner_number".to_string(),
        ] }],
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Vehicle Colour",
        "impound_vehicle_colour",
        Some(settings.get_str("impound_vehicle_colour")),
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Vehicle Model",
        "impound_vehicle_model",
        Some(settings.get_str("impound_vehicle_model")),
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Vehicle Plate",
        "impound_vehicle_plate",
        Some(settings.get_str("impound_vehicle_plate")),
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Vehicle VIN",
        "impound_vehicle_vin",
        Some(settings.get_str("impound_vehicle_vin")),
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Vehicle Owner",
        "impound_vehicle_owner",
        Some(settings.get_str("impound_vehicle_owner")),
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Vehicle Owner Number",
        "impound_vehicle_owner_number",
        Some(settings.get_str("impound_vehicle_owner_number")),
    ));
    let mut location_menu = Vec::new();
    location_menu.push(MenuItem::action(
        "fa-solid fa-location-crosshairs",
        "Paleto",
        vec![
            Action::SetSetting { setting: "impound_location".to_string(), value: "Paleto".to_string() },
            Action::NavigateBack,
        ],
    ));
    location_menu.push(MenuItem::action(
        "fa-solid fa-location-crosshairs",
        "Downtown",
        vec![
            Action::SetSetting { setting: "impound_location".to_string(), value: "Downtown".to_string() },
            Action::NavigateBack,
        ],
    ));
    impound_vehicle.push(MenuItem::submenu(
        "fa-solid fa-keyboard",
        "Location",
        location_menu,
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Deputies Involved",
        "impound_deputies",
        Some(settings.get_str("impound_deputies")),
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Image URL of the vehicle",
        "impound_image_url",
        Some(settings.get_str("impound_image_url")),
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Description of vehicle condition",
        "impound_vehicle_condition",
        Some(settings.get_str("impound_vehicle_condition")),
    ));
    impound_vehicle.push(MenuItem::setting(
        "fa-solid fa-keyboard",
        "Reason for impound",
        "impound_reason",
        Some(settings.get_str("impound_reason")),
    ));
    impound_vehicle.push(MenuItem::action(
        "fa-solid fa-check",
        "Generate Report",
        vec![
            Action::Required(vec![
                "name".to_string(), "badge".to_string(), "active_callsign".to_string(),
                "impound_plate".to_string(), "impound_vehicle_colour".to_string(),
                "impound_location".to_string(), "impound_deputies".to_string(),
                "impound_image_url".to_string(), "impound_vehicle_condition".to_string(),
                "impound_reason".to_string(),
            ]),
            Action::Generate { report_type: ReportType::Impound },
        ],
    ));
    m.push(MenuItem::submenu("fa-solid fa-keyboard", "Report", impound_vehicle));
    m
}

fn menu_scene_management() -> Vec<MenuItem> {
    let mut m = Vec::new();
    m.push(MenuItem::action("1", "Grab barriers from cruiser trunk", vec![Action::Send("/melow grabs some barriers from the trunk of the cruiser, placing them under their arms".to_string())]));
    m.push(MenuItem::action("2", "Construct barriers", vec![Action::Send("/melow unfolds the barriers one by one and secures them in place".to_string())]));
    for (name, cmd) in [
        ("Blockade - Arrow", "/blockade arrow"),
        ("Blockade - Blue Barrier", "/blockade barrier"),
        ("Blockade - Red Road Barrier", "/blockade barrier2"),
        ("Blockade - Police Tape", "/blockade barrier3"),
        ("Blockade - Body Collection Tape", "/blockade barrier4"),
        ("Blockade - Medical Tape", "/blockade barrier5"),
        ("Blockade - Cone", "/blockade cone"),
        ("Blockade - Evidence Marker 1", "/blockade em1"),
        ("Blockade - Evidence Marker 2", "/blockade em2"),
        ("Blockade - Evidence Marker 3", "/blockade em3"),
        ("Blockade - Evidence Marker 4", "/blockade em4"),
        ("Blockade - Evidence Marker 5", "/blockade em5"),
    ] {
        m.push(MenuItem::action("fa-solid fa-road-barrier", name, vec![Action::Send(cmd.to_string())]));
    }
    m.push(MenuItem::action("fa-solid fa-times", "/RemoveBlockade", vec![Action::Send("/RemoveBlockade".to_string())]));
    m.push(MenuItem::action("fa-solid fa-times", "Destruct barriers", vec![
        Action::Send("/melow folds the barriers one by one, picking them up as they go along".to_string()),
        Action::Delay(1500),
        Action::Send("/RemoveAllBlockades".to_string()),
    ]));
    m.push(MenuItem::action("4", "Put barriers back in cruiser trunk", vec![Action::Send("/melow places the barriers back in the trunk of the cruiser".to_string())]));
    m
}

fn menu_bls(settings: &Settings) -> MenuItem {
    let mut bls_menu = Vec::new();
    bls_menu.push(MenuItem::action("1", "Grab BLS kit from cruiser trunk", vec![
        Action::Send("/melow grabs a BLS kit from the trunk of the cruiser".to_string()),
        Action::Delay(1500),
        Action::Send("/panim medbag".to_string()),
    ]));
    bls_menu.push(MenuItem::action("2", "Set the BLS kit down", vec![
        Action::Send("/melow sets the BLS kit on the ground".to_string()),
        Action::Delay(1500),
        Action::Send("/blockade bls".to_string()),
    ]));
    bls_menu.push(MenuItem::action("3", "Inspect injuries", vec![
        Action::Send("/anim medic".to_string()),
        Action::Delay(1500),
        Action::Send("/melow closely inspects you for any obvious injuries".to_string()),
        Action::Delay(3500),
        Action::Send("/dolow What would I see?".to_string()),
    ]));
    bls_menu.push(MenuItem::action("4", "Pick the BLS kit up", vec![
        Action::Send("/melow picks the BLS kit up off the ground".to_string()),
        Action::Delay(1500),
        Action::Send("/removeblockade".to_string()),
    ]));
    bls_menu.push(MenuItem::action("5", "Put the BLS kit back in the cruiser", vec![
        Action::Send("/melow puts the BLS kit back in the trunk of the cruiser".to_string()),
    ]));

    let sib = settings.get_str("sib");
    if sib == "rimmer" {
        let mut gsw_menu = Vec::new();
        gsw_menu.push(MenuItem::action("1", "Hemostatic Powder", vec![
            Action::Send("/melow takes some hemostatic powder from the BLS kit and pours it into the wounds".to_string()),
        ]));
        gsw_menu.push(MenuItem::action("2", "Gauze Pads", vec![
            Action::Send("/melow then takes some gauze pads and begins to apply them firmly to the GSWs".to_string()),
        ]));
        gsw_menu.push(MenuItem::action("3", "Bandages", vec![
            Action::Send("/melow takes some bandages, wrapping the gauze pad several times and securing it tightly".to_string()),
        ]));
        bls_menu.push(MenuItem::submenu("fa-solid fa-gun", "Gun Shot Wounds", gsw_menu));
    }

    MenuItem::submenu("fa-solid fa-suitcase-medical", "BLS Kit", bls_menu)
}

fn menu_department_radio(settings: &Settings) -> Vec<MenuItem> {
    let mut m = Vec::new();
    m.push(MenuItem::setting(
        "fa-solid fa-user-group",
        "Number of 10-15s",
        "department_num_1015",
        Some(settings.get_str("department_num_1015")),
    ));
    m.push(MenuItem::setting(
        "fa-solid fa-clock",
        "ETA (minutes)",
        "department_eta_1015",
        Some(settings.get_str("department_eta_1015")),
    ));
    let num = settings.get_str("department_num_1015");
    let eta = settings.get_str("department_eta_1015");
    let num_s = if num != "1" { "s" } else { "" };
    let eta_s = if eta != "1" { "s" } else { "" };
    m.push(MenuItem::action(
        "fa-solid fa-user-lock",
        format!("Notify of 10-15's enroute"),
        vec![
            Action::Required(vec!["department_num_1015".to_string(), "department_eta_1015".to_string()]),
            Action::Send(format!("/deplow SD to DOC, enroute with {}x 10-15{}, eta {} minute{}, able to receive?", num, num_s, eta, eta_s)),
        ],
    ));
    m.push(MenuItem::action(
        "fa-solid fa-car",
        "Pursuit Entering PD Juro",
        vec![
            Action::Required(vec!["department_num_1015".to_string(), "department_eta_1015".to_string()]),
            Action::Send("/deplow SD to PD, pursuit entering your jurisdiction, code 4".to_string()),
        ],
    ));
    m.push(MenuItem::action(
        "fa-solid fa-helicopter",
        "Pursuit entering PD Juro",
        vec![
            Action::Required(vec!["department_num_1015".to_string(), "department_eta_1015".to_string()]),
            Action::Send("/deplow SD to PD, pursuit entering your jurisdiction, with Alpha above, code 4".to_string()),
        ],
    ));
    m.push(MenuItem::action(
        "fa-solid fa-triangle-exclamation",
        "Pursuit entering PD Juro (Code 3, JTAC 1)",
        vec![
            Action::Required(vec!["department_num_1015".to_string(), "department_eta_1015".to_string()]),
            Action::Send("/deplow SD to PD, pursuit entering your jurisdiction, code 3, JTAC-1".to_string()),
        ],
    ));
    m.push(MenuItem::action(
        "fa-solid fa-wrench",
        "Vehicle Repair",
        vec![Action::Send("/dep SD to PD, show one unit entering your jurisdiction for vehicle repair".to_string())],
    ));
    m
}

fn menu_utilities() -> Vec<MenuItem> {
    vec![
        MenuItem::action("fa-solid fa-car", "Delete Cruiser", vec![Action::Send("/delcruiser".to_string())]),
        MenuItem::action("fa-solid fa-money-check-dollar", "Pay Toll", vec![Action::Send("/paytoll".to_string())]),
        MenuItem::action("fa-solid fa-dungeon", "Gate", vec![Action::Send("/gate".to_string())]),
        MenuItem::submenu(
            "fa-solid fa-gauge-high",
            "Cruise Control",
            vec![
                MenuItem::action("fa-solid fa-gauge", "50 kmh", vec![Action::Send("/cruise 50".to_string())]),
                MenuItem::action("fa-solid fa-gauge", "80 kmh", vec![Action::Send("/cruise 80".to_string())]),
                MenuItem::action("fa-solid fa-gauge-high", "120 kmh", vec![Action::Send("/cruise 120".to_string())]),
                MenuItem::action("fa-solid fa-gauge-high", "145 kmh", vec![Action::Send("/cruise 145".to_string())]),
            ],
        ),
    ]
}

fn atc_airports(setting: &str) -> Vec<MenuItem> {
    let icon = "fa-solid fa-location-crosshairs";
    let mut m = Vec::new();
    for (name, value) in [
        ("Los Santos International Airport", "LSIA"),
        ("Sandy Shores Airfield", "KSSA"),
        ("Grapeseed Airfield", "GA"),
        ("Cayo Perico", "CAYO"),
        ("Fort Zancudo", "FZ"),
        ("Paleto", "Paleto"),
        ("City Hall", "City Hall"),
    ] {
        m.push(MenuItem::action(
            icon,
            name,
            vec![
                Action::SetSetting { setting: setting.to_string(), value: value.to_string() },
                Action::NavigateBack,
            ],
        ));
    }
    m.push(MenuItem::setting(icon, "Custom", setting, None));
    m
}

fn atc_runway_pads(setting: &str) -> Vec<MenuItem> {
    let icon = "fa-solid fa-location-crosshairs";
    let mut m = Vec::new();
    for (name, value) in [
        ("Helipad 1", "Helipad 1"),
        ("Helipad 2", "Helipad 2"),
        ("Gov Pad 1", "Gov Pad 1"),
        ("LSIA:30R", "30R"),
        ("LSIA:30L", "30L"),
        ("FZ:30E", "30E"),
        ("FZ:30W", "30W"),
        ("KSSA:25R", "25R"),
        ("KSSA:7L", "7L"),
        ("CAYO:20E", "20E"),
        ("CAYO:20W", "20W"),
    ] {
        m.push(MenuItem::action(
            icon,
            name,
            vec![
                Action::SetSetting { setting: setting.to_string(), value: value.to_string() },
                Action::NavigateBack,
            ],
        ));
    }
    m.push(MenuItem::setting(icon, "Custom", setting, None));
    m
}

fn flight_plan_menu(settings: &Settings) -> Vec<MenuItem> {
    let mut m = Vec::new();
    let mut departing_from = MenuItem::submenu(
        "fa-solid fa-plane-departure",
        "Departing From Location",
        atc_airports("atc_departure_location"),
    );
    departing_from.description = Some(settings.get_str("atc_departure_location"));
    m.push(departing_from);

    let mut departing_entity = MenuItem::submenu(
        "fa-solid fa-plane-departure",
        "Departing From Runway/Pad",
        atc_runway_pads("atc_departure_entity"),
    );
    departing_entity.description = Some(settings.get_str("atc_departure_entity"));
    m.push(departing_entity);

    let mut altitude = MenuItem::submenu(
        "fa-solid fa-gauge",
        "Altitude",
        vec![
            MenuItem::action("fa-solid fa-gauge", "750ft", vec![
                Action::SetSetting { setting: "atc_altitude".to_string(), value: "750".to_string() },
                Action::NavigateBack,
            ]),
            MenuItem::action("fa-solid fa-gauge", "2000ft", vec![
                Action::SetSetting { setting: "atc_altitude".to_string(), value: "2000".to_string() },
                Action::NavigateBack,
            ]),
            MenuItem::action("fa-solid fa-gauge", "35000ft", vec![
                Action::SetSetting { setting: "atc_altitude".to_string(), value: "35000".to_string() },
                Action::NavigateBack,
            ]),
        ],
    );
    altitude.description = Some(settings.get_str("atc_altitude"));
    m.push(altitude);

    let mut heading = MenuItem::submenu(
        "fa-solid fa-compass",
        "Heading",
        vec![
            MenuItem::action("fa-solid fa-compass", "Northbound", vec![
                Action::SetSetting { setting: "atc_heading".to_string(), value: "northbound".to_string() },
                Action::NavigateBack,
            ]),
            MenuItem::action("fa-solid fa-compass", "Southbound", vec![
                Action::SetSetting { setting: "atc_heading".to_string(), value: "southbound".to_string() },
                Action::NavigateBack,
            ]),
            MenuItem::action("fa-solid fa-compass", "Eastbound", vec![
                Action::SetSetting { setting: "atc_heading".to_string(), value: "eastbound".to_string() },
                Action::NavigateBack,
            ]),
            MenuItem::action("fa-solid fa-compass", "Westbound", vec![
                Action::SetSetting { setting: "atc_heading".to_string(), value: "westbound".to_string() },
                Action::NavigateBack,
            ]),
        ],
    );
    heading.description = Some(settings.get_str("atc_heading"));
    m.push(heading);

    let mut arriving_location = MenuItem::submenu(
        "fa-solid fa-plane-arrival",
        "Arriving to Location",
        atc_airports("atc_arrival_location"),
    );
    arriving_location.description = Some(settings.get_str("atc_arrival_location"));
    m.push(arriving_location);

    let mut arriving_entity = MenuItem::submenu(
        "fa-solid fa-plane-arrival",
        "Arriving on Runway/Pad",
        atc_runway_pads("atc_arrival_entity"),
    );
    arriving_entity.description = Some(settings.get_str("atc_arrival_entity"));
    m.push(arriving_entity);

    m
}

fn flight_checks_internal() -> Vec<MenuItem> {
    vec![
        MenuItem::action("1", "Check the cabin interior", vec![Action::Send("/melow flicks on the battery switch, engages the circuit breaker and checks the fuel, instruments and lights are all operational".to_string())]),
        MenuItem::action("2", "Pre engine start", vec![
            Action::Send("/melow fastens {their} harness, putting on {their} headset".to_string()),
            Action::Delay(3500),
            Action::Send("/melow checks all doors are secured, tests the controls and ensures the collective is fully down".to_string()),
        ]),
        MenuItem::action("3", "Post engine start", vec![
            Action::Send("/melow turns on the fuel pump and presses the ignition switch".to_string()),
            Action::Delay(3500),
            Action::Send("/dolow Engine tempratures rising".to_string()),
        ]),
        MenuItem::action("4", "~10 secs after engine start", vec![Action::Send("/dolow Engine tempratures optimal".to_string())]),
        MenuItem::action("5", "Shutdown procedure", vec![Action::Send("/melow turns the engine off, disengages the fuel pump and switches off the electronics".to_string())]),
    ]
}

fn flight_checks_heli_external() -> Vec<MenuItem> {
    vec![
        MenuItem::action("1", "Check the nose section", vec![Action::Send("/melow checks the nose of the helicopter, examining the windshield, air vent and landing light".to_string())]),
        MenuItem::action("2", "Check the landing gear", vec![Action::Send("/melow checks the landing gear, looking for any signs of damage".to_string())]),
        MenuItem::action("3", "Check the engine", vec![Action::Send("/melow checks the engine, examining the air intake, fuel lines and overall condition".to_string())]),
        MenuItem::action("4", "Check the main rotor", vec![Action::Send("/melow checks the main rotor, examining the blades and pitch change boots".to_string())]),
        MenuItem::action("5", "Check the tail rotor", vec![Action::Send("/melow checks the tail rotor, examining the blades, gearbox oil and rod ends".to_string())]),
        MenuItem::action("6", "Check the overall condition", vec![Action::Send("/melow checks the overall condition of the aircraft, looking for any visible signs of damage".to_string())]),
    ]
}

fn flight_checks_plane_external() -> Vec<MenuItem> {
    vec![
        MenuItem::action("1", "Check the nose section", vec![Action::Send("/melow checks the nose of the aircraft, examining the windshield, air vent and landing light".to_string())]),
        MenuItem::action("2", "Check the landing gear", vec![Action::Send("/melow checks the landing gear, looking for any signs of damage".to_string())]),
        MenuItem::action("3", "Check the engine", vec![Action::Send("/melow checks the engine, examining the air intake, fuel lines and overall condition".to_string())]),
        MenuItem::action("4", "Check the flaps", vec![Action::Send("/melow inspects the flaps and the airleons, ensuring full movement".to_string())]),
        MenuItem::action("5", "Check the overall condition", vec![Action::Send("/melow checks the overall condition of the aircraft, looking for any visible signs of damage".to_string())]),
    ]
}

fn menu_flight(settings: &Settings) -> Vec<MenuItem> {
    let callsign = settings.get_str("active_callsign");
    let mut m = Vec::new();

    // Alpha Communications
    m.push(MenuItem::submenu(
        "fa-solid fa-tower-observation",
        "Alpha Communications",
        vec![
            MenuItem::action("fa-solid fa-plane-departure", "Asecnding from Sandy", vec![
                Action::Send(format!("/rlow {callsign} to dispatch, ascending to 600ft from Sandy Station, Helipad 1, 10-8 for calls")),
                Action::Delay(1500),
                Action::Send(format!("/atc {callsign} to TOWER, ascending to 600ft from Sandy Station, Helipad 1, Priority C")),
            ]),
            MenuItem::action("fa-solid fa-plane-arrival", "Descending to Sandy", vec![
                Action::Send(format!("/rlow {callsign} to dispatch, descending to Sandy Station, Helipad 1")),
                Action::Delay(1500),
                Action::Send(format!("/atc {callsign} to TOWER, descending from 600ft to Sandy Station, Helipad 1")),
            ]),
            MenuItem::action("fa-solid fa-plane-departure", "Asecnding from Paleto", vec![
                Action::Send(format!("/rlow {callsign} to dispatch, ascending to 600ft from Paleto Station, Helipad 1, 10-8 for calls")),
                Action::Delay(1500),
                Action::Send(format!("/atc {callsign} to TOWER, ascending to 600ft from Paleto Station, Helipad 1, Priority C")),
            ]),
            MenuItem::action("fa-solid fa-plane-arrival", "Descending to Paleto", vec![
                Action::Send(format!("/rlow {callsign} to dispatch, descending to Paleto Station, Helipad 1")),
                Action::Delay(1500),
                Action::Send(format!("/atc {callsign} to TOWER, descending from 600ft to Paleto Station, Helipad 1")),
            ]),
            MenuItem::action("fa-solid fa-plane-departure", "Asecnding from Davis", vec![
                Action::Send(format!("/rlow {callsign} to dispatch, ascending to 1500ft from Davis, Helipad 1, 10-8 for calls")),
                Action::Delay(1500),
                Action::Send(format!("/atc {callsign} to TOWER, ascending to 1500ft from Davis, Helipad 1, Priority C")),
            ]),
            MenuItem::action("fa-solid fa-plane-arrival", "Descending to Davis", vec![
                Action::Send(format!("/rlow {callsign} to dispatch, descending to Davis, Helipad 1")),
                Action::Delay(1500),
                Action::Send(format!("/atc {callsign} to TOWER, descending from 1500ft to Davis, Helipad 1")),
            ]),
        ],
    ));

    // Flight Checks
    m.push(MenuItem::submenu(
        "fa-solid fa-plane-circle-check",
        "Flight Checks",
        vec![
            MenuItem::submenu("fa-solid fa-helicopter", "Helicopter - Internal", flight_checks_internal()),
            MenuItem::submenu("fa-solid fa-helicopter", "Helicopter - External", flight_checks_heli_external()),
            MenuItem::submenu("fa-solid fa-jet-fighter", "Plane - Internal", flight_checks_internal()),
            MenuItem::submenu("fa-solid fa-jet-fighter", "Plane - External", flight_checks_plane_external()),
        ],
    ));

    // Civilian TOWER
    let dep_loc = settings.get_str("atc_departure_location");
    let dep_entity = settings.get_str("atc_departure_entity");
    let arr_loc = settings.get_str("atc_arrival_location");
    let arr_entity = settings.get_str("atc_arrival_entity");
    let altitude = settings.get_str("atc_altitude");
    let heading = settings.get_str("atc_heading");
    m.push(MenuItem::submenu(
        "fa-solid fa-tower-observation",
        "Civilian TOWER",
        vec![
            MenuItem::submenu("fa-solid fa-gear", "Flight Plan", flight_plan_menu(settings)),
            MenuItem::action("fa-solid fa-plane-departure", "Basic take off and ascend", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_departure_location".to_string(), "atc_departure_entity".to_string(), "atc_altitude".to_string(), "atc_heading".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, taking off from {dep_loc} {dep_entity}, ascending to {altitude}ft and heading {heading}")),
            ]),
            MenuItem::action("fa-solid fa-plane-arrival", "Basic descend and land", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_altitude".to_string(), "atc_arrival_location".to_string(), "atc_arrival_entity".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, descending from {altitude}ft and landing at {arr_loc} {arr_entity}")),
            ]),
            MenuItem::action("1", "Taxi to departure", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_departure_location".to_string(), "atc_departure_entity".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, taxiing to {dep_loc} {dep_entity}")),
            ]),
            MenuItem::action("2", "Ready for takeoff", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_departure_location".to_string(), "atc_departure_entity".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, ready for takeoff {dep_loc} {dep_entity}")),
            ]),
            MenuItem::action("3", "Clear for takeoff", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_departure_location".to_string(), "atc_departure_entity".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, clear for takeoff {dep_loc} {dep_entity}?")),
            ]),
            MenuItem::action("4", "Ascending to altitude", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_altitude".to_string(), "atc_departure_location".to_string(), "atc_departure_entity".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, ascending to {altitude}ft from {dep_loc} {dep_entity}")),
            ]),
            MenuItem::action("5", "Descending from altitude", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_altitude".to_string(), "atc_arrival_location".to_string(), "atc_arrival_entity".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, descending from {altitude}ft to {arr_loc} {arr_entity}")),
            ]),
            MenuItem::action("6", "Clearance to land", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_arrival_location".to_string(), "atc_arrival_entity".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, clearance to land {arr_loc} {arr_entity}?")),
            ]),
            MenuItem::action("7", "On final approach", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_arrival_location".to_string(), "atc_arrival_entity".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, on final approach to {arr_loc} {arr_entity}")),
            ]),
            MenuItem::action("8", "Touchdown / landed", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_arrival_location".to_string(), "atc_arrival_entity".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, touchdown {arr_loc} {arr_entity}")),
            ]),
            MenuItem::action("9", "Taxiing to hangar", vec![
                Action::Required(vec!["active_callsign".to_string(), "atc_arrival_location".to_string()]),
                Action::Send(format!("/atc {callsign} to TOWER, taxiing to hangar from {arr_loc}")),
            ]),
        ],
    ));

    m
}

fn menu_sib(settings: &Settings) -> Vec<MenuItem> {
    let mut m = Vec::new();
    m.push(MenuItem::setting(
        "fa-solid fa-plus",
        "Import List",
        "trace_import",
        Some(settings.get_str("trace_import")),
    ));
    m.push(MenuItem::action(
        "",
        "/ame starts tracing",
        vec![Action::Send("/ame opens the MDC, navigating to the tracing app and conducts a series of traces".to_string())],
    ));
    m
}

fn menu_hotkeys(settings: &Settings, keybinds: &Keybinds) -> Vec<MenuItem> {
    let mut m = Vec::new();
    let builtins = [
        ("focus_app", "Focus SD Tool", None),
        ("up", "Navigate Up", None),
        ("down", "Navigate Down", None),
        ("back", "Go Back / Close Menu", None),
        ("enter", "Enter / Select", None),
        ("copy_lp", "Copy LP from Chat", Some("/copy_lp")),
        ("cruise_80", "/cruise 80", Some("/cruise 80")),
        ("cruise_120", "/cruise 120", Some("/cruise 120")),
        ("cruise_145", "/cruise 145", Some("/cruise 145")),
        ("gate", "/gate", Some("/gate")),
    ];
    for (id, name, _cmd) in builtins {
        let deleted = settings.keybind_deleted(id);
        if deleted {
            continue;
        }
        let kb_desc = keybinds.get(id).and_then(|v| v.as_deref()).unwrap_or("Unassigned").to_string();
        let mut sub = Vec::new();
        sub.push(MenuItem::action(
            "fa-solid fa-keyboard",
            "Assign Keybind",
            vec![Action::Keybind { keybind_id: id.to_string() }],
        ));
        sub.push(MenuItem::action(
            "fa-solid fa-trash",
            "Delete Keybind",
            vec![Action::DeleteKeybind { keybind_id: id.to_string(), is_builtin: true }],
        ));
        m.push(MenuItem::submenu(
            "fa-solid fa-keyboard",
            format!("{} ({})", name, kb_desc),
            sub,
        ));
    }

    if let Some(custom) = settings.get("custom_keybinds").and_then(|v| v.as_array()) {
        for item in custom {
            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let _cmd = item.get("command").and_then(|v| v.as_str()).unwrap_or("");
            let deleted = settings.keybind_deleted(id);
            if deleted {
                continue;
            }
            let kb_desc = keybinds.get(id).and_then(|v| v.as_deref()).unwrap_or("Unassigned").to_string();
            let mut sub = Vec::new();
            sub.push(MenuItem::action(
                "fa-solid fa-keyboard",
                "Assign Keybind",
                vec![Action::Keybind { keybind_id: id.to_string() }],
            ));
            sub.push(MenuItem::action(
                "fa-solid fa-pen-to-square",
                "Edit Name & Command",
                vec![Action::EditKeybind { keybind_id: id.to_string() }],
            ));
            sub.push(MenuItem::action(
                "fa-solid fa-trash",
                "Delete Keybind",
                vec![Action::DeleteKeybind { keybind_id: id.to_string(), is_builtin: false }],
            ));
            m.push(MenuItem::submenu(
                "fa-solid fa-keyboard",
                format!("{} ({})", name, kb_desc),
                sub,
            ));
        }
    }

    m.push(MenuItem::action(
        "fa-solid fa-plus",
        "Add Custom Keybind",
        vec![Action::AddKeybind],
    ));

    m
}
