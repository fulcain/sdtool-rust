use time::format_description::FormatItem;

/// Format strings matching the original JavaScript en-GB output.
/// We build these at runtime via time::format_description::parse.
pub const FMT_FULL: &str =
    "[day padding:zero]/[month padding:zero]/[year], [hour padding:zero]:[minute padding:zero]:[second padding:zero]";

pub const FMT_DATE: &str = "[day padding:zero]/[month padding:zero]/[year]";

pub const FMT_TIME: &str = "[hour padding:zero]:[minute padding:zero]";

pub fn parse_full() -> Vec<FormatItem<'static>> {
    time::format_description::parse(FMT_FULL).expect("valid format")
}

pub fn parse_date() -> Vec<FormatItem<'static>> {
    time::format_description::parse(FMT_DATE).expect("valid format")
}

pub fn parse_time() -> Vec<FormatItem<'static>> {
    time::format_description::parse(FMT_TIME).expect("valid format")
}
