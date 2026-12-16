
use merman::Renderer;
use log::info;
use std::{error::Error,fs};


fn main() -> Result<(),Box<dyn Error + 'static>>{
    let pkg = env!("CARGO_PKG_NAME");
    let ver = env!("CARGO_PKG_VERSION");
    env_logger::init();
    info!("Version: {} {}", pkg, ver);

    let input = fs::read_to_string("input.mmd")?;

    let output = Renderer::new().render_svg(&input).expect("Failed to render SVG");

    fs::write("diagram.svg", output.svg())?;

    Ok(())
}
