//! Dev-C++ project (.dev) files. Keys this program does not know are kept as they are.
mod ini;
mod layout;
#[cfg(test)]
mod tests;

use crate::compiler::Kind;
use ini::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub use layout::UnitLayout;

/// Data structure for Project.
pub struct Project {
    pub path: PathBuf,
    sections: Vec<(String, Vec<(String, String)>)>,
    modified: bool,
}

impl Project {
    /// Parses project text into a project structure.
    pub fn parse(path: PathBuf, text: &str) -> Project {
        Project {
            path,
            sections: parse_ini_text(text),
            modified: false,
        }
    }

    /// Loads a Dev-C++ project file from disk.
    pub fn load(path: PathBuf) -> Result<Project, String> {
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        let mut project = Project::parse(path, &String::from_utf8_lossy(&bytes));
        if project.get("Project", "UnitCount").is_none() {
            return Err("This is not a Dev-C++ project file".into());
        }
        // TProject.Open reports every missing unit and marks the project
        // modified so the user is prompted to save it on close.
        if !project.missing_files().is_empty() {
            project.set_modified(true);
        }
        Ok(project)
    }

    /// Creates a new value with default fields.
    pub fn new(path: PathBuf, name: &str, kind: Kind, is_cpp: bool) -> Project {
        let kind = match kind {
            Kind::Executable => "1",
            Kind::StaticLib => "2",
            Kind::SharedLib => "3",
        };
        let cpp = if is_cpp { "1" } else { "0" };
        let text = format!(
            "[Project]\nFileName={}\nName={name}\nType={kind}\nVer=2\nIsCpp={cpp}\nUnitCount=0\n",
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        Project::parse(path, &text)
    }

    /// Returns a raw project property value.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        ini_get(&self.sections, section, key)
    }

    /// Sets a raw project property value.
    pub fn set(&mut self, section: &str, key: &str, value: &str) {
        ini_set(&mut self.sections, section, key, value);
        self.modified = true;
    }

    /// Returns whether the project has unsaved changes.
    pub fn is_modified(&self) -> bool {
        self.modified
    }

    /// Marks the project as modified or saved.
    pub fn set_modified(&mut self, value: bool) {
        self.modified = value;
    }

    /// Saves the project to a new path.
    pub fn save_as(&mut self, path: PathBuf) -> Result<(), String> {
        self.path = path;
        let name = self
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.set("Project", "FileName", &name);
        self.save()
    }

    /// Saves the project to its current path.
    pub fn save(&mut self) -> Result<(), String> {
        let result = write_ini(&self.path, &self.sections);
        if result.is_ok() {
            self.modified = false;
        }
        result
    }

    /// Returns the project name.
    pub fn name(&self) -> &str {
        self.get("Project", "Name").unwrap_or("Project")
    }

    /// Returns the project directory.
    pub fn dir(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new("."))
    }

    fn count(&self) -> usize {
        self.get("Project", "UnitCount")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
            .min(10_000)
    }

    fn resolve(&self, name: &str) -> PathBuf {
        self.dir().join(name.replace('\\', "/"))
    }

    /// Returns all source files referenced by the project.
    pub fn files(&self) -> Vec<PathBuf> {
        (1..=self.count())
            .filter_map(|i| self.get(&format!("Unit{i}"), "FileName"))
            .map(|n| self.resolve(n))
            .collect()
    }

    /// Returns the unit index for a file path.
    pub fn unit_index_of(&self, path: &Path) -> Option<usize> {
        self.files().iter().position(|f| f == path)
    }

    /// Missing unit files, reported when opening a project like Dev-C++ does.
    pub fn missing_files(&self) -> Vec<PathBuf> {
        self.files().into_iter().filter(|f| !f.is_file()).collect()
    }

    /// The files the compiler has to build (headers are left out).
    pub fn sources(&self) -> Vec<PathBuf> {
        (1..=self.count())
            .filter_map(|i| {
                let s = format!("Unit{i}");
                if self.get(&s, "Compile") == Some("0") {
                    return None;
                }
                let p = self.resolve(self.get(&s, "FileName")?);
                let ext = p.extension()?.to_string_lossy().to_lowercase();
                ["c", "cpp", "cc", "cxx"]
                    .contains(&ext.as_str())
                    .then_some(p)
            })
            .collect()
    }

    /// Adds a file to the project if not already present.
    pub fn add(&mut self, file: &Path) {
        if self.files().iter().any(|f| f == file) {
            return;
        }
        let name = file
            .strip_prefix(self.dir())
            .unwrap_or(file)
            .to_string_lossy()
            .into_owned();
        let n = self.count() + 1;
        let s = format!("Unit{n}");
        self.set(&s, "FileName", &name);
        self.set(&s, "Compile", "1");
        self.set(&s, "Link", "1");
        self.set("Project", "UnitCount", &n.to_string());
    }

    /// Removes a file from the project; the file itself stays on disk.
    pub fn remove(&mut self, index: usize) {
        let n = self.count();
        if index >= n {
            return;
        }
        let mut units: Vec<Vec<(String, String)>> = (1..=n)
            .map(|i| {
                let name = format!("Unit{i}");
                self.sections
                    .iter()
                    .find(|s| s.0.eq_ignore_ascii_case(&name))
                    .map(|s| s.1.clone())
                    .unwrap_or_default()
            })
            .collect();
        units.remove(index);
        let first_unit = self.sections.iter().position(|s| is_unit_section(&s.0));
        self.sections.retain(|s| !is_unit_section(&s.0));
        let insert_at = first_unit.map_or(self.sections.len(), |i| i.min(self.sections.len()));
        for (i, entries) in units.into_iter().enumerate() {
            self.sections
                .insert(insert_at + i, (format!("Unit{}", i + 1), entries));
        }
        self.set("Project", "UnitCount", &(n - 1).to_string());
    }

    /// Returns the project kind.
    pub fn kind(&self) -> Kind {
        match self.get("Project", "Type") {
            Some("2") => Kind::StaticLib,
            Some("3") => Kind::SharedLib,
            _ => Kind::Executable,
        }
    }

    /// Returns the output executable path for the project.
    pub fn output(&self) -> PathBuf {
        let name: String = self
            .name()
            .chars()
            .map(|c| if c == '/' { '_' } else { c })
            .collect();
        match self.kind() {
            Kind::Executable => {
                self.dir()
                    .join(if name.is_empty() || name == "." || name == ".." {
                        "program".into()
                    } else {
                        name
                    })
            }
            Kind::StaticLib => self.dir().join(format!("lib{name}.a")),
            Kind::SharedLib => self.dir().join(format!("lib{name}.so")),
        }
    }

    /// Options are stored as one line, separated by "_@@_".
    pub fn flags(&self, key: &str) -> String {
        self.get("Project", key)
            .unwrap_or("")
            .replace("_@@_", " ")
            .trim()
            .to_string()
    }

    /// Sets a compiler or linker flag property.
    pub fn set_flags(&mut self, key: &str, value: &str) {
        let v: String = value
            .split_whitespace()
            .map(|f| format!("{f}_@@_"))
            .collect();
        self.set("Project", key, &v);
    }
}
