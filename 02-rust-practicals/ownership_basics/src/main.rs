#[derive(Debug)]
enum SandboxError {
    EmptyCommand,
    UnauthorizedRoot,
}

#[derive(Debug)]
enum ProcessState {
    Ready,
    Running { pid: u32 },
    Exited(i32),
}

struct TaskConfig {
    name: String,
    command: String,
    allow_root: bool,
    state: ProcessState,
}

impl TaskConfig {
    fn new(name: &str, command: &str, allow_root: bool) -> Self {
        Self {
            name: name.to_string(),
            command: command.to_string(),
            allow_root,
            state: ProcessState::Ready,
        }
    }

    fn validate(&self) -> Result<(), SandboxError> {
        if self.command.trim().is_empty() {
            return Err(SandboxError::EmptyCommand);
        }
        if self.command.starts_with("sudo") && !self.allow_root {
            return Err(SandboxError::UnauthorizedRoot);
        }
        Ok(())
    }

    fn start(&mut self, simulated_pid: u32) -> Result<(), SandboxError> {
        self.validate()?;
        self.state = ProcessState::Running { pid: simulated_pid };
        Ok(())
    }
}

fn archive_task(mut task: TaskConfig, exit_code: i32) {
    task.state = ProcessState::Exited(exit_code);
    println!("[Archived] Task '{}' finished with state: {:?}", task.name, task.state);
}

fn main() {
    let mut valid_task = TaskConfig::new("list-dir", "ls -la", false);
    let mut invalid_task = TaskConfig::new("priv-esc", "sudo rm -rf /", false);

    match valid_task.start(1042) {
        Ok(()) => println!("[Started] '{}' -> {:?}", valid_task.name, valid_task.state),
        Err(e) => println!("[Error] Failed to start '{}': {:?}", valid_task.name, e),
    }

    if let Err(err) = invalid_task.start(1043) {
        println!("[Blocked] '{}' rejected with error: {:?}", invalid_task.name, err);
    }

    archive_task(valid_task, 0);
}
