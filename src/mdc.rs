/// Parse MDC (Mobile Data Computer) output copied from the case log.
///
/// The MDC output is a whitespace-separated list of fields. Based on the
/// original JavaScript implementation, the fields at fixed indices are:
///   [18] [19] -> Registered Owner (RO)
///   [20] -> Vehicle model
///   [21] -> License plate
///   [25] -> VIN
///   [26] -> Phone number
///
/// Returns the extracted fields, or None if the input doesn't have enough
/// whitespace-separated tokens.
pub fn parse_mdc(input: &str) -> Option<MdcInfo> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.len() < 27 {
        return None;
    }
    Some(MdcInfo {
        ro: format!("{} {}", parts[18], parts[19]),
        vehicle: parts[20].to_string(),
        plate: parts[21].to_string(),
        vin: parts[25].to_string(),
        phone: parts[26].to_string(),
    })
}

#[derive(Debug, Clone)]
pub struct MdcInfo {
    pub ro: String,
    pub vehicle: String,
    pub plate: String,
    pub vin: String,
    pub phone: String,
}

/// Current date/time formatted en-GB, matching the original JS output.
/// e.g. "31/12/2026, 23:59:59"
pub fn now_formatted() -> String {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    now.format(&crate::time_format::parse_full()).unwrap_or_default()
}

/// Current date only, en-GB: "31/12/2026"
pub fn now_dmy() -> String {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    now.format(&crate::time_format::parse_date()).unwrap_or_default()
}

/// Current time only, en-GB: "23:59"
pub fn now_time() -> String {
    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    now.format(&crate::time_format::parse_time()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_mdc() {
        // Mirrors the example in the original utilities.js
        let input = "Owner Vehicle License Plate Plate Version Latest Plate Record VIN: Total Charges Total Citations Total Imprisonments Matei Knight Manchez HBJJWOHO 2 HBJJWOHO (2) 7NHCAHJA1WTCVA000 4651214 86 130 32";
        let info = parse_mdc(input).unwrap();
        assert_eq!(info.ro, "Matei Knight");
        assert_eq!(info.vehicle, "Manchez");
        assert_eq!(info.plate, "HBJJWOHO");
        assert_eq!(info.vin, "7NHCAHJA1WTCVA000");
        assert_eq!(info.phone, "4651214");
    }

    #[test]
    fn test_parse_mdc_too_short() {
        assert!(parse_mdc("not enough fields here").is_none());
    }
}
