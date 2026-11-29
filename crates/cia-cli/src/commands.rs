//! Command implementations (§27.5).

use anyhow::Result;

pub fn check(path: &str, infer: bool) -> Result<()> {
    let source = std::fs::read_to_string(path)?;
    match cia_verify::check_source_with(&source, infer) {
        Ok(file) => {
            let _ = file;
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
    let source = std::fs::read_to_string(path)?;
    let started = std::time::Instant::now();

    // Parse first: a verifier diagnostic is cheaper to read than a runtime trap,
    // and running tests over a dossier that does not verify would measure the
    // wrong thing.
    if let Err(diags) = cia_verify::check_source(&source) {
        for d in &diags {
            println!("{}", d);
        }
        std::process::exit(1);
    }
    let parsed = cia_syntax::parser::parse_lossy(&source);
    let file = parsed.file;
    let report = cia_exec::interpreter::run_tests(&file, 2_000_000);
    let ms = started.elapsed().as_secs_f64() * 1000.0;

    for o in &report.outcomes {
        if !o.passed {
            println!("FAIL|T:{}|{}", o.name, o.detail);
        }
    }
    println!("{}", report.summary(ms));

    if mutate {
        // §8.2 mutation testing is not implemented yet; say so rather than
        // pretending the run covered it (the summary reports zero mutants).
        eprintln!("cia test: --mutate is not implemented yet; no mutants were run");
    }
    if report.passed() != report.outcomes.len() {
        std::process::exit(1);
    }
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
