//! Command implementations (§27.5).

use anyhow::Result;

pub fn check(path: &str) -> Result<()> {
    let source = std::fs::read_to_string(path)?;
    match cia_verify::check_source(&source) {
        Ok(file) => {
            println!("TEST|pass=1/1|fns={}|tests={}", file.functions.len(), file.tests.len());
            Ok(())
        }
        Err(diags) => {
            for d in &diags {
                println!("{}", d);
            }
            std::process::exit(1);
        }
    }
}

pub fn test(path: &str, mutate: bool) -> Result<()> {
    let _ = (std::fs::read_to_string(path)?, mutate);
    // TODO: check + tree-walk T-blocks + mocks + asserts
    eprintln!("cia test: not yet implemented — saw {} (mutate={})", path, mutate);
    Ok(())
}

pub fn fuzz(path: Option<String>, seconds: u64) -> Result<()> {
    let _ = (path, seconds);
    // TODO: random valid dossier generator
    eprintln!("cia fuzz: not yet implemented");
    Ok(())
}

pub fn patch(path: &str, patch: &str) -> Result<()> {
    let _ = (std::fs::read_to_string(path)?, std::fs::read_to_string(patch)?);
    // TODO: apply .cia.patch with SSA + collision rules
    eprintln!("cia patch: not yet implemented");
    Ok(())
}

pub fn fmt(path: &str, compact: bool) -> Result<()> {
    let _ = (std::fs::read_to_string(path)?, compact);
    // TODO: reformat; --compact renumbers registers
    eprintln!("cia fmt: not yet implemented — compact={}", compact);
    Ok(())
}

pub fn fix(path: &str) -> Result<()> {
    let _ = std::fs::read_to_string(path)?;
    // TODO: auto-fix common errors
    eprintln!("cia fix: not yet implemented");
    Ok(())
}

pub fn oracle_run(path: &str) -> Result<()> {
    let _ = std::fs::read_to_string(path)?;
    // TODO: deserialize #in rows, execute, compare to #out/#err, evaluate #invariant
    eprintln!("cia oracle run: not yet implemented");
    Ok(())
}
