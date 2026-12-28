use crate::editor::datetime::{format_at, preview};

#[test]
fn date_previews_match_the_examples() {
    assert_eq!(preview("yyyy-MM-dd HH:mm:ss"), "1985-10-26 16:24:42");
    assert_eq!(preview("H:m d/M/yyyy"), "16:24 26/10/1985");
    assert_eq!(preview("MMM d, yyyy  tt h:m"), "Oct 26, 1985  PM 4:24");
    assert_eq!(preview("ddd 'at' hh:mm t"), "Sat at 04:24 P");
    assert_eq!(preview("%Y-%m-%d %H:%M:%S"), "1985-10-26 16:24:42");
}

#[test]
fn date_order_only_affects_builtin_formats() {
    let time = chrono::NaiveDate::from_ymd_opt(2004, 2, 9).unwrap().and_hms_opt(0, 3, 1).unwrap();
    for command in ["INSERT_DATETIME_LONG", "INSERT_DATETIME_SHORT"] {
        assert!(format_at(time, command, "", false).starts_with("00:03 "));
        assert!(format_at(time, command, "", true).ends_with(" 00:03"));
    }
    for reverse in [true, false] {
        assert_eq!(format_at(time, "CUSTOM", "yy M d H:m:s tt", reverse), "04 2 9 0:3:1 AM");
    }
}
