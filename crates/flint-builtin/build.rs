fn main() {
    if std::env::var("PROFILE").unwrap_or_default() == "debug" {
        cc::Build::new()
            .file("tests/helper.c")
            .flag_if_supported("-Wno-frame-address")
            .compile("helper");
    }
}
