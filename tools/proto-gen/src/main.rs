use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("missing output directory")?;
    let schema = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../crates/ibkr-proto/schema");
    prost_build::Config::new()
        .out_dir(output)
        .btree_map(["."])
        .compile_protos(&[schema.join("read_only.proto")], &[schema])?;
    Ok(())
}
