//! Collects what nfetch shows. Anything that cannot be read is left out.

use sysinfo::{
    CpuRefreshKind, Disks, MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, System,
};

use crate::platform;

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
const MIB: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Portuguese,
}

impl Language {
    pub fn from_code(code: &str) -> Self {
        if code.to_ascii_lowercase().starts_with("pt") {
            Language::Portuguese
        } else {
            Language::English
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Os,
    Machine,
    Kernel,
    Uptime,
    Shell,
    Terminal,
    Screen,
    Cpu,
    Gpu,
    Memory,
    Disk,
    Battery,
    Font,
    Theme,
    Usage,
}

impl Field {
    /// Name used in JSON output.
    pub fn key(self) -> &'static str {
        match self {
            Field::Os => "os",
            Field::Machine => "machine",
            Field::Kernel => "kernel",
            Field::Uptime => "uptime",
            Field::Shell => "shell",
            Field::Terminal => "terminal",
            Field::Screen => "screen",
            Field::Cpu => "cpu",
            Field::Gpu => "gpu",
            Field::Memory => "memory",
            Field::Disk => "disk",
            Field::Battery => "battery",
            Field::Font => "font",
            Field::Theme => "theme",
            Field::Usage => "usage",
        }
    }

    pub fn label(self, language: Language) -> &'static str {
        let (english, portuguese) = match self {
            Field::Os => ("OS", "Sistema"),
            Field::Machine => ("Machine", "Máquina"),
            Field::Kernel => ("Kernel", "Kernel"),
            Field::Uptime => ("Uptime", "Ligado há"),
            Field::Shell => ("Shell", "Shell"),
            Field::Terminal => ("Terminal", "Terminal"),
            Field::Screen => ("Screen", "Tela"),
            Field::Cpu => ("CPU", "Processador"),
            Field::Gpu => ("GPU", "Vídeo"),
            Field::Memory => ("Memory", "Memória"),
            Field::Disk => ("Disk", "Disco"),
            Field::Battery => ("Battery", "Bateria"),
            Field::Font => ("Font", "Fonte"),
            Field::Theme => ("Theme", "Tema"),
            Field::Usage => ("Using", "Consumo"),
        };
        match language {
            Language::English => english,
            Language::Portuguese => portuguese,
        }
    }
}

#[derive(Debug)]
pub struct Info {
    pub language: Language,
    pub user: String,
    pub host: String,
    pub fields: Vec<(Field, String)>,
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// Removes trademark marks and repeated spaces from hardware names.
pub fn tidy(name: &str) -> String {
    let name = name
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace(" CPU", "");
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn duration(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    match (days, hours) {
        (0, 0) => format!("{minutes} min"),
        (0, _) => format!("{hours} h {minutes} min"),
        _ => format!("{days} d {hours} h {minutes} min"),
    }
}

fn amount(used: u64, total: u64) -> Option<String> {
    (total > 0).then(|| {
        let percent = (used as f64 / total as f64 * 100.0).round();
        format!(
            "{:.1} / {:.1} GB ({percent}%)",
            used as f64 / GIB,
            total as f64 / GIB
        )
    })
}

fn shell_name(program: &str) -> String {
    match program.trim_end_matches(".exe") {
        "pwsh" => "PowerShell".to_owned(),
        "powershell" => "Windows PowerShell".to_owned(),
        other => other.to_owned(),
    }
}

/// The program that started nfetch.
fn parent_name(system: &mut System) -> Option<String> {
    let mut refresh = |pid: Pid| {
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing(),
        );
        system
            .process(pid)
            .map(|p| (p.parent(), p.name().to_string_lossy().to_lowercase()))
    };
    let (parent, _) = refresh(Pid::from_u32(std::process::id()))?;
    refresh(parent?).map(|(_, name)| name)
}

impl Info {
    pub fn collect(language: Language) -> Self {
        let mut fields = Vec::new();
        let mut add = |field: Field, value: Option<String>| {
            if let Some(value) = value.filter(|value| !value.is_empty()) {
                fields.push((field, value));
            }
        };
        let mut system = System::new().ok();
        let inside = env("NEURALTERM").is_some();

        add(Field::Os, System::long_os_version().ok());
        add(Field::Machine, platform::machine());
        add(Field::Kernel, System::kernel_version().ok());
        add(Field::Uptime, System::uptime().ok().map(duration));
        add(
            Field::Shell,
            env("NEURALTERM_SHELL")
                .or_else(|| system.as_mut().and_then(parent_name))
                .map(|name| shell_name(&name)),
        );
        add(
            Field::Terminal,
            if inside {
                Some(format!("neuralterm {}", env!("CARGO_PKG_VERSION")))
            } else {
                env("TERM_PROGRAM")
            },
        );
        add(Field::Screen, platform::screen());

        if let Some(system) = system.as_mut() {
            system.refresh_cpu_list(CpuRefreshKind::nothing());
            add(
                Field::Cpu,
                system.cpus().first().map(|cpu| {
                    let threads = system.cpus().len();
                    let (cores_word, threads_word) = match language {
                        Language::English => ("cores", "threads"),
                        Language::Portuguese => ("núcleos", "threads"),
                    };
                    match System::physical_core_count() {
                        Ok(cores) => format!(
                            "{} ({cores} {cores_word}, {threads} {threads_word})",
                            tidy(cpu.brand())
                        ),
                        Err(_) => tidy(cpu.brand()),
                    }
                }),
            );
        }
        for gpu in platform::gpus() {
            add(Field::Gpu, Some(tidy(&gpu)));
        }
        if let Some(system) = system.as_mut() {
            system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
            add(
                Field::Memory,
                amount(system.used_memory(), system.total_memory()),
            );
        }
        if let Ok(disks) = Disks::new_with_refreshed_list() {
            let root = env("SystemDrive").map_or_else(|| "/".to_owned(), |drive| drive + "\\");
            add(
                Field::Disk,
                disks
                    .iter()
                    .find(|disk| disk.mount_point().to_string_lossy() == root)
                    .and_then(|disk| {
                        let used = disk.total_space().saturating_sub(disk.available_space());
                        amount(used, disk.total_space())
                    }),
            );
        }
        add(
            Field::Battery,
            platform::battery().map(|(percent, plugged)| {
                let state = match (plugged, language) {
                    (false, _) => "",
                    (true, Language::English) => " (plugged in)",
                    (true, Language::Portuguese) => " (na tomada)",
                };
                format!("{percent}%{state}")
            }),
        );
        add(Field::Font, env("NEURALTERM_FONT"));
        add(Field::Theme, inside.then(|| "neural-dark".to_owned()));
        add(
            Field::Usage,
            env("NEURALTERM_PID")
                .and_then(|pid| pid.parse().ok())
                .zip(system.as_mut())
                .and_then(|(pid, system)| {
                    let pid = Pid::from_u32(pid);
                    system.refresh_processes_specifics(
                        ProcessesToUpdate::Some(&[pid]),
                        true,
                        ProcessRefreshKind::nothing().with_memory(),
                    );
                    system
                        .process(pid)
                        .map(|process| format!("{} MB RAM", process.memory() / MIB))
                }),
        );

        Self {
            language,
            user: env("USERNAME")
                .or_else(|| env("USER"))
                .unwrap_or_else(|| "user".to_owned()),
            host: System::host_name().unwrap_or_else(|_| "computer".to_owned()),
            fields,
        }
    }

    pub fn sample(language: Language) -> Self {
        let fields = [
            (Field::Os, "Windows 11"),
            (Field::Machine, "Example Laptop 14"),
            (Field::Uptime, "2 h 5 min"),
            (Field::Shell, "Windows PowerShell"),
            (Field::Terminal, "neuralterm"),
            (Field::Screen, "1920 x 1080 @ 60 Hz"),
            (Field::Cpu, "Example CPU @ 2.00GHz"),
            (Field::Gpu, "Example Graphics"),
            (Field::Memory, "6.2 / 16.0 GB (39%)"),
            (Field::Disk, "120.0 / 476.0 GB (25%)"),
            (Field::Battery, "80%"),
            (Field::Font, "Consolas"),
            (Field::Theme, "neural-dark"),
        ];
        Self {
            language,
            user: "user".to_owned(),
            host: "computer".to_owned(),
            fields: fields.map(|(field, v)| (field, v.to_owned())).to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        assert_eq!(duration(59), "0 min");
        assert_eq!(duration(3_900), "1 h 5 min");
        assert_eq!(duration(90_000), "1 d 1 h 0 min");
    }

    #[test]
    fn hardware_names_are_tidied() {
        assert_eq!(
            tidy("Intel(R) Core(TM) i7-0000 CPU @ 2.00GHz  "),
            "Intel Core i7-0000 @ 2.00GHz"
        );
    }

    #[test]
    fn amounts_need_a_total() {
        assert_eq!(amount(0, 0), None);
        assert_eq!(
            amount(1 << 30, 4 << 30).as_deref(),
            Some("1.0 / 4.0 GB (25%)")
        );
    }

    #[test]
    fn collecting_works_on_this_machine() {
        let info = Info::collect(Language::English);
        assert!(info.fields.iter().any(|(field, _)| *field == Field::Memory));
    }
}
