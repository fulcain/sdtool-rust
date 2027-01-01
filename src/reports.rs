use crate::settings::Settings;

/// Generate a forum-ready traffic stop report (BBCode) matching the original
/// JavaScript output in traffic_stop.js.
pub fn traffic_stop_report(settings: &Settings) -> String {
    let citation_name = settings.get_str("traffic_stop_citation");
    let fine: i64 = match citation_name.as_str() {
        "VC01 - Speeding 1st Degree" => 1000,
        "VC02 - Speeding 2nd Degree" => 2000,
        "VC03 - Speeding 3rd Degree" => 3500,
        "VC04 - Illegal Parking" => 500,
        "VC05 - Improper Traffic Maneuvers" => 500,
        "VC06 - Following or Impeding Emergency Response" => 1000,
        "VC07 - Operating a Vehicle Without A License On Your Person" => 500,
        "VC08 - Negligent Operation of a Road or Marine Vehicle" => 1500,
        "VC09 - Blocking Intersection" => 500,
        "VC10 - Unroadworthy Vehicle" => 500,
        "VC11 - Failure to Pay a Toll" => 3000,
        "VC12 - Operating an Unregistered Vehicle" => 1000,
        "Verbal Warning" => 0,
        _ => 0,
    };
    let demerit: i64 = match citation_name.as_str() {
        "VC02 - Speeding 2nd Degree" | "VC03 - Speeding 3rd Degree"
        | "VC05 - Improper Traffic Maneuvers" | "VC06 - Following or Impeding Emergency Response"
        | "VC07 - Operating a Vehicle Without A License On Your Person"
        | "VC08 - Negligent Operation of a Road or Marine Vehicle" | "VC09 - Blocking Intersection"
        | "VC10 - Unroadworthy Vehicle" | "VC11 - Failure to Pay a Toll"
        | "VC12 - Operating an Unregistered Vehicle" => 3,
        _ => 0,
    };

    let apply_demerit = settings.get_bool("traffic_stop_apply_demerit");
    let current_demerits: i64 = settings.get_i64("traffic_stop_demerits");
    let new_total = current_demerits + 1;
    let license_suspended = demerit > 0 && new_total % demerit == 0;

    let mut outcome = String::from("[list]");
    if citation_name == "Verbal Warning" {
        outcome.push_str("[*] Issued: Verbal Warning.");
    } else {
        outcome.push_str(&format!("[*] Issued Citation: {}.", citation_name));
        outcome.push_str(&format!("[*] Fine: ${}.", fine));
        outcome.push_str(&format!(
            "[*] Demerit Applied: {}.",
            if apply_demerit && demerit > 0 { "Yes" } else { "No" }
        ));
        if apply_demerit && demerit > 0 {
            outcome.push_str(&format!(
                "[*] New Total Demerits: {}.",
                new_total
            ));
        }
        if apply_demerit && demerit > 0 && license_suspended {
            outcome.push_str(&format!(
                "[*] License Suspended: Yes."
            ));
        }
    }
    outcome.push_str("[/list]");

    let reason = settings.get_str("traffic_stop_reason");
    let reason = if reason.is_empty() { "Speeding".to_string() } else { reason };

    let date = super::mdc::now_formatted();

    format!(
        r#"[img]https://i.imgur.com/a3aDjGi.png[/img][divbox=white]
[img]https://i.imgur.com/nbsW4gJ.png[/img][aligntable=right,0,0,0,0,0,0][right][font=Arial][b]
[size=150]Los Santos County Sheriff's Department[/size][/b]
[size=140]"[i]A TRADITION OF SERVICE[/i]"[/size][/font][/right][/aligntable]
[hr]
[list=none][b][size=115]TRAFFIC STOP DETAILS[/size][/b]
[list=none]
[b]Location[/b]: {}
[b]Reason for Stop[/b]: {}
[b]Approx. Time and Date[/b]: {}
[b]Traffic Stop Outcome[/b]: {}
[/list]

[hr]

[b][size=115]VEHICLE DETAILS[/size][/b]
[list=none]
[b]Vehicle Driver[/b]: {}
[b]Vehicle Owner[/b]: {} (#{})
[b]License Plate[/b]: {}
[b]Vehicle VIN[/b]: {}
[b]Vehicle Model[/b]: {}
[b]Vehicle Color[/b]: {}
[b]Occupants(If Applicable)[/b]: {}
[/list]

[/divbox]
[lssdfooter][/lssdfooter]"#,
        settings.get_str("traffic_stop_location"),
        reason,
        date,
        outcome,
        settings.get_str("traffic_stop_ro").replace('_', " "),
        settings.get_str("traffic_stop_ro").replace('_', " "),
        settings.get_str("traffic_stop_ro_number"),
        settings.get_str("traffic_stop_plate"),
        settings.get_str("traffic_stop_vin"),
        settings.get_str("traffic_stop_vehicle"),
        settings.get_str("traffic_stop_colour"),
        settings.get_str("traffic_stop_occupants"),
    )
}

/// Generate a forum-ready impound report (BBCode) matching impound.js.
pub fn impound_report(settings: &Settings) -> String {
    let date = super::mdc::now_formatted();

    format!(
        r#"[img]https://i.imgur.com/MOJnM5B.png[/img]
[divbox=white]
[size=115]IMPOUND REPORT[/size]

[hr]
[list=none][b][size=115]DEPUTY DETAILS[/size][/b]
[list=none]
[b]Full Name:[/b] {}
[b]Badge Number:[/b] {}
[b]Callsign:[/b] {}
[/list]

[b][size=115]VEHICLE DETAILS[/size][/b]
[list=none]
[b]Vehicle Model[/b]: {}
[b]Vehicle Color[/b]: {}
[b]License Plate[/b]: {}
[b]Vehicle VIN[/b]: {}
[b]Vehicle Owner[/b]: {} (#{})
[b]Miscelleanous Details:[/b]: {}
[/list]

[b][size=115]IMPOUND DETAILS[/size][/b]
[list=none]
[b]Date and Time[/b]: {}
[b]Location[/b]: {}
[b]Brief Statement of Impounding Reason[/b]: {}
[b]Deputies Involved[/b]: {}
[b]Documented Evidence[/b]:
[img]{}[/img]
[/list][/list]

[hr][/hr]
[/divbox]
[img]https://i.imgur.com/PTqp5LP.png[/img]"#,
        settings.get_str("name"),
        settings.get_str("badge"),
        settings.get_str("active_callsign"),
        settings.get_str("impound_vehicle_model"),
        settings.get_str("impound_vehicle_colour"),
        settings.get_str("impound_vehicle_plate"),
        settings.get_str("impound_vehicle_vin"),
        settings.get_str("impound_vehicle_owner").replace('_', " "),
        settings.get_str("impound_vehicle_owner_number"),
        settings.get_str("impound_vehicle_condition"),
        date,
        settings.get_str("impound_location"),
        settings.get_str("impound_reason"),
        settings.get_str("impound_deputies"),
        settings.get_str("impound_image_url"),
    )
}
