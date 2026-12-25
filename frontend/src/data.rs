use serde::{Deserialize, Serialize};

pub const EMBEDDED_PROJECTS_JSON: &str = include_str!("../../content/projects.json");
pub const EMBEDDED_CV_MD: &str = include_str!("../../content/cv.md");

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Project {
    pub id: String,
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub image_path: Option<String>,
    #[serde(default = "default_review")]
    pub needs_review: bool,
}

fn default_review() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Skill {
    pub name: String,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CvProfile {
    pub name: String,
    pub bio: String,
    pub education: Vec<String>,
    pub skills: Vec<Skill>,
    pub experience: Vec<String>,
    pub contact: Vec<String>,
}

pub fn load_embedded_projects() -> Vec<Project> {
    serde_json::from_str(EMBEDDED_PROJECTS_JSON).unwrap_or_default()
}

pub fn parse_cv_markdown(raw: &str) -> CvProfile {
    let mut name = String::from("Mahasiswa Teknik Informatika");
    let mut bio = String::new();
    let mut education = Vec::new();
    let mut skills = Vec::new();
    let mut experience = Vec::new();
    let mut contact = Vec::new();
    let mut section = "";

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(h1) = trimmed.strip_prefix("# ") {
            name = h1.trim().to_string();
            section = "intro";
            continue;
        }
        if let Some(h2) = trimmed.strip_prefix("## ") {
            section = match h2.trim().to_lowercase().as_str() {
                "pendidikan" | "education" => "education",
                "keahlian" | "skills" => "skills",
                "pengalaman" | "experience" => "experience",
                "kontak" | "contact" => "contact",
                _ => "other",
            };
            continue;
        }
        if section == "intro" && bio.is_empty() {
            bio = trimmed.to_string();
            continue;
        }
        if let Some(bullet) = trimmed.strip_prefix("- ") {
            let item = bullet.trim();
            if item.is_empty() {
                continue;
            }
            match section {
                "education" => education.push(item.to_string()),
                "skills" => {
                    for part in item.split(',') {
                        let s = part.trim();
                        if !s.is_empty() {
                            skills.push(Skill {
                                name: s.to_string(),
                                level: None,
                                category: None,
                            });
                        }
                    }
                }
                "experience" => experience.push(item.to_string()),
                "contact" => contact.push(item.to_string()),
                _ => {}
            }
        }
    }

    CvProfile {
        name,
        bio,
        education,
        skills,
        experience,
        contact,
    }
}
