use rand::Rng;
use rand::distr::Alphanumeric;
use vergen_gitcl::{Build, Emitter, Gitcl};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gitcl = Gitcl::builder()
        .sha(true) // outputs 'VERGEN_GIT_SHA', and sets the 'short' flag true
        .commit_date(true) // outputs 'VERGEN_GIT_COMMIT_DATE'
        .build();

    let build = Build::builder()
        .build_date(true) // outputs 'VERGEN_BUILD_DATE'
        .build();

    let in_git = std::process::Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .is_ok_and(|o| o.status.success());

    let mut emitter = Emitter::default();
    emitter.add_instructions(&build)?;
    if in_git {
        emitter.add_instructions(&gitcl)?;
    } else {
        let sha = std::env::var("VERGEN_GIT_SHA").unwrap_or_else(|_| "unknown".to_string());
        let date =
            std::env::var("VERGEN_GIT_COMMIT_DATE").unwrap_or_else(|_| "unknown".to_string());
        println!("cargo:rustc-env=VERGEN_GIT_SHA={sha}");
        println!("cargo:rustc-env=VERGEN_GIT_COMMIT_DATE={date}");
    }
    emitter.emit().expect("Unable to generate the cargo keys!");
    let build_id = match std::env::var("SOURCE_DATE_EPOCH") {
        Ok(val) => val,
        Err(_) => rand::rng()
            .sample_iter(Alphanumeric)
            .take(8)
            .map(char::from)
            .collect(),
    };

    println!("cargo:rustc-env=LIBRESPOT_BUILD_ID={build_id}");
    Ok(())
}
