use slint_build::CompilerConfiguration;

fn main() {
    let project = std::env::var_os("DEP_NYANPASU_MATERIAL_PROJECT")
        .expect("nyanpasu-material exports its library");
    let config = CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_edition((1, 19))
        // The tests look elements up by name.
        .with_debug_info(true)
        .with_library_paths([("nyanpasu-material".into(), project.into())].into());
    slint_build::compile_with_config("ui/specimens.slint", config).expect("the specimens compile");
}
