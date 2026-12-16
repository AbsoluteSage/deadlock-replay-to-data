//! Which entity classes carry ability state? Prints every class name containing "Ability" and how many updates it had.
//!     cargo run --release --example ability_classes -- <demo.dem>
use std::collections::BTreeMap;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: ability_classes <demo.dem>")?;
    let parser = boon::Parser::from_file(std::path::Path::new(&path))?;
    let mut seen: BTreeMap<String, u64> = BTreeMap::new();
    parser.run_to_end(|ctx| {
        for &i in ctx.entities().updated_indices() {
            if let Some(e) = ctx.entities().get(i) {
                if e.class_name.contains("Ability") {
                    *seen.entry(e.class_name.to_string()).or_default() += 1;
                }
            }
        }
    })?;
    for (k, v) in seen {
        println!("{v:>9} {k}");
    }
    Ok(())
}
