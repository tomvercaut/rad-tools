use crate::Error;
use serde::{Deserialize, Serialize};
use std::fmt::{Debug, Display};
use std::str::FromStr;
use tracing::error;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum DicomPathGeneratorType {
    #[default]
    #[serde(rename = "dicom_default")]
    Default,
    #[serde(rename = "dicom_uzg")]
    Uzg,
}

impl FromStr for DicomPathGeneratorType {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "dicom_default" => Ok(DicomPathGeneratorType::Default),
            "dicom_uzg" => Ok(DicomPathGeneratorType::Uzg),
            _ => {
                error!("Invalid path generator type: {}", s);
                Err(Error::InvalidFromStrToPathGeneratorType)
            }
        }
    }
}

impl Debug for DicomPathGeneratorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Display for DicomPathGeneratorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            DicomPathGeneratorType::Default => "dicom_default".to_string(),
            DicomPathGeneratorType::Uzg => "dicom_uzg".to_string(),
        };
        write!(f, "{}", str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize)]
    struct TestConfig {
        path_generator: DicomPathGeneratorType,
    }

    #[test]
    fn test_serialize_path_generator_type() {
        assert_eq!(
            toml::to_string(&TestConfig {
                path_generator: DicomPathGeneratorType::Default,
            })
            .unwrap(),
            "path_generator = \"dicom_default\"\n"
        );
        assert_eq!(
            toml::to_string(&TestConfig {
                path_generator: DicomPathGeneratorType::Uzg,
            })
            .unwrap(),
            "path_generator = \"dicom_uzg\"\n"
        );
    }

    #[test]
    fn test_deserialize_path_generator_type() {
        assert_eq!(
            toml::from_str::<TestConfig>("path_generator = \"dicom_default\"")
                .unwrap()
                .path_generator,
            DicomPathGeneratorType::Default,
        );
        assert_eq!(
            toml::from_str::<TestConfig>("path_generator = \"dicom_uzg\"")
                .unwrap()
                .path_generator,
            DicomPathGeneratorType::Uzg,
        );
    }

    #[test]
    fn test_deserialize_invalid_path_generator_type() {
        assert!(toml::from_str::<TestConfig>("path_generator = \"invalid\"").is_err());
    }
}
