use std::{
    env,
    ffi::OsString,
    fs,
    io,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RunMode {
    Ask,
    #[default]
    Work,
    Squad,
}

impl RunMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ask => "Ask",
            Self::Work => "Work",
            Self::Squad => "Squad",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ExecutionProfile {
    Safe,
    Workspace,
    #[default]
    FullAccess,
}

impl ExecutionProfile {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Safe => "Safe",
            Self::Workspace => "Workspace",
            Self::FullAccess => "Full Access",
        }
    }
}

#[derive(Clone, Debug)]
pub struct HetaState {
    pub mode: RunMode,
    pub execution_profile: ExecutionProfile,
    pub projects_root: PathBuf,
    pub max_subagents: usize,
}

impl HetaState {
    pub fn from_environment() -> io::Result<Self> {
        let projects_root = match env::var_os("HETA_PROJECTS_ROOT") {
            Some(value) => PathBuf::from(value),
            None => env::current_dir()?,
        };

        if !projects_root.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "projects root does not exist or is not a directory: {}",
                    projects_root.display()
                ),
            ));
        }

        Ok(Self {
            mode: RunMode::Work,
            execution_profile: ExecutionProfile::FullAccess,
            projects_root,
            max_subagents: 8,
        })
    }
}

#[derive(Clone, Debug)]
pub struct ProjectSummary {
    pub name: String,
    pub path: PathBuf,
}

pub fn discover_projects(root: &Path) -> io::Result<Vec<ProjectSummary>> {
    let mut projects = Vec::new();

    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let path = entry.path();
        if !path.join(".git").exists() {
            continue;
        }

        projects.push(ProjectSummary {
            name: entry.file_name().to_string_lossy().into_owned(),
            path,
        });
    }

    if projects.is_empty() && root.join(".git").exists() {
        projects.push(ProjectSummary {
            name: root
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| root.display().to_string()),
            path: root.to_path_buf(),
        });
    }

    projects.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    Ok(projects)
}

#[derive(Clone, Debug)]
pub struct PiRpcSpec {
    pub repo_root: PathBuf,
    pub working_directory: PathBuf,
}

impl PiRpcSpec {
    pub fn new(repo_root: impl Into<PathBuf>, working_directory: impl Into<PathBuf>) -> Self {
        Self {
            repo_root: repo_root.into(),
            working_directory: working_directory.into(),
        }
    }

    pub fn cli_path(&self) -> PathBuf {
        self.repo_root.join("packages/coding-agent/src/cli.ts")
    }

    pub fn tsx_path(&self) -> PathBuf {
        if cfg!(windows) {
            self.repo_root.join("node_modules/.bin/tsx.cmd")
        } else {
            self.repo_root.join("node_modules/.bin/tsx")
        }
    }

    pub fn validate(&self) -> io::Result<()> {
        let cli_path = self.cli_path();
        if !cli_path.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Pi CLI source not found: {}", cli_path.display()),
            ));
        }

        let tsx_path = self.tsx_path();
        if !tsx_path.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "tsx runner not found: {}. Run npm install --ignore-scripts first.",
                    tsx_path.display()
                ),
            ));
        }

        if !self.working_directory.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "working directory does not exist: {}",
                    self.working_directory.display()
                ),
            ));
        }

        Ok(())
    }

    pub fn command(&self) -> io::Result<Command> {
        self.validate()?;

        let mut command = Command::new(self.tsx_path());
        command
            .arg(self.cli_path())
            .arg("--mode")
            .arg("rpc")
            .current_dir(&self.working_directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        Ok(command)
    }

    pub fn spawn(&self) -> io::Result<Child> {
        self.command()?.spawn()
    }

    pub fn display_command(&self) -> Vec<OsString> {
        vec![
            self.tsx_path().into_os_string(),
            self.cli_path().into_os_string(),
            OsString::from("--mode"),
            OsString::from("rpc"),
        ]
    }
}
