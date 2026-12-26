use infrarust_api::plugin::PluginMetadata;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct VelocityPluginMetadata {
    pub id: String,
    pub name: Option<String>,
    pub version: Option<String>,
    pub authors: Option<Vec<String>>,
    pub description: Option<String>,
    pub dependencies: Option<Vec<VelocityPluginDependency>>,
    pub main: String,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct VelocityPluginDependency {
    pub id: String,
    #[serde(default)]
    pub optional: bool,
}

impl From<VelocityPluginMetadata> for PluginMetadata {
    fn from(val: VelocityPluginMetadata) -> Self {
        let mut metadata = PluginMetadata::new(
            val.id.clone(),
            val.name.unwrap_or(val.id),
            val.version.unwrap_or("unknown".to_owned()),
        );
        if let Some(description) = val.description {
            metadata = metadata.description(description);
        }
        for author in val.authors.unwrap_or_default().iter() {
            metadata = metadata.author(author);
        }
        for dependency in val.dependencies.unwrap_or_default().into_iter() {
            if dependency.optional {
                metadata = metadata.optional_dependency(dependency.id);
            } else {
                metadata = metadata.depends_on(dependency.id);
            }
        }
        metadata
    }
}
