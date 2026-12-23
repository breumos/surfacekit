//! One Rust struct is the settings form, the validation, and the stored shape.

use laravel::errors::Status;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

/// The input an editor sees for a setting, chosen by the setting's Rust type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "control", rename_all = "snake_case")]
pub enum Control {
    Text,
    Prose,
    Link,
    Toggle,
    Number,
    Select {
        options: &'static [&'static str],
    },
    /// The blocks of a page, which editors change on the page itself.
    Blocks,
}

#[derive(Clone, Debug, Serialize)]
pub struct Field {
    pub name: &'static str,
    pub label: &'static str,
    #[serde(flatten)]
    pub control: Control,
}

/// A type that can be one setting.
pub trait Setting: Serialize + DeserializeOwned {
    const CONTROL: Control;
}

impl Setting for String {
    const CONTROL: Control = Control::Text;
}

impl Setting for bool {
    const CONTROL: Control = Control::Toggle;
}

impl Setting for u32 {
    const CONTROL: Control = Control::Number;
}

/// Several paragraphs of plain text, separated by blank lines.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Prose(pub String);

impl Prose {
    pub fn paragraphs(&self) -> impl Iterator<Item = &str> {
        self.0.split("\n\n").map(str::trim).filter(|text| !text.is_empty())
    }
}

impl Setting for Prose {
    const CONTROL: Control = Control::Prose;
}

/// A link target that can't run a script: a path, a fragment, or an http(s) or mailto URL.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Link(String);

impl Link {
    pub fn parse(target: impl Into<String>) -> Result<Self, &'static str> {
        let target = target.into();
        let relative = target.starts_with('#') || (target.starts_with('/') && !target.starts_with("//"));
        let absolute = ["https://", "http://", "mailto:"].iter().any(|scheme| target.starts_with(scheme));

        // Browsers drop control characters and read `\` as `/`, so neither may hide a scheme or host...
        if (relative || absolute) && !target.contains(|c: char| c.is_control() || c == '\\') {
            Ok(Self(target))
        } else {
            Err("a link starts with /, #, https://, http:// or mailto:")
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for Link {
    fn default() -> Self {
        Self("/".to_owned())
    }
}

impl<'de> Deserialize<'de> for Link {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::parse(String::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl Setting for Link {
    const CONTROL: Control = Control::Link;
}

/// A struct whose fields are all settings. Declare one with [`settings!`](crate::settings).
pub trait Settings: Serialize + DeserializeOwned + Default + Send + Sync + 'static {
    fn fields() -> Vec<Field>;
}

/// A [`Settings`] type with its type erased, so a registry can hold many of them.
#[derive(Clone, Copy, Debug)]
pub struct Schema {
    pub fields: fn() -> Vec<Field>,
    pub default: fn() -> Value,
    normalize: fn(Value) -> Result<Value, serde_json::Error>,
}

#[derive(Debug, thiserror::Error, Status)]
#[status(422)]
pub enum PatchError {
    #[error("there is no setting named `{0}`")]
    UnknownField(String),
    #[error("{0}")]
    Invalid(#[from] serde_json::Error),
}

impl Schema {
    pub fn of<T: Settings>() -> Self {
        Self {
            fields: T::fields,
            default: || serde_json::to_value(T::default()).unwrap_or_default(),
            normalize: |value| serde_json::to_value(serde_json::from_value::<T>(value)?),
        }
    }

    /// Change some settings of a stored value. The result went through the Rust type, so a value
    /// that the type refuses is never stored.
    pub fn patch(&self, stored: &Value, changes: Map<String, Value>) -> Result<Value, PatchError> {
        let fields = (self.fields)();
        let mut settings = stored.as_object().cloned().unwrap_or_default();

        for (name, value) in changes {
            if !fields.iter().any(|field| field.name == name && field.control != Control::Blocks) {
                return Err(PatchError::UnknownField(name));
            }

            settings.insert(name, value);
        }

        Ok((self.normalize)(Value::Object(settings))?)
    }
}

/// Declare a [`Settings`] struct: a label, a field, a type and a default for each setting.
///
/// A setting that is missing from stored content takes its default, so adding a field to a
/// component doesn't break the pages that already use it.
#[macro_export]
macro_rules! settings {
    ($(#[$meta:meta])* pub struct $name:ident {
        $($label:literal $field:ident: $type:ty = $default:expr,)*
    }) => {
        $(#[$meta])*
        #[derive(Clone, Debug, $crate::serde::Serialize, $crate::serde::Deserialize)]
        #[serde(crate = "surfacekit::serde", default)]
        pub struct $name {
            $(pub $field: $type,)*
        }

        impl Default for $name {
            fn default() -> Self {
                Self { $($field: $default,)* }
            }
        }

        impl $crate::Settings for $name {
            fn fields() -> Vec<$crate::Field> {
                vec![$($crate::Field {
                    name: stringify!($field),
                    label: $label,
                    control: <$type as $crate::Setting>::CONTROL,
                },)*]
            }
        }
    };
}

/// Declare an enum that editors pick from a list. The first variant is the default.
#[macro_export]
macro_rules! choice {
    ($(#[$meta:meta])* pub enum $name:ident { $first:ident = $first_value:literal $(, $variant:ident = $value:literal)* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, $crate::serde::Serialize, $crate::serde::Deserialize)]
        #[serde(crate = "surfacekit::serde")]
        pub enum $name {
            #[default]
            #[serde(rename = $first_value)]
            $first,
            $(#[serde(rename = $value)] $variant,)*
        }

        impl $name {
            pub const fn as_str(self) -> &'static str {
                match self {
                    Self::$first => $first_value,
                    $(Self::$variant => $value,)*
                }
            }
        }

        impl $crate::Setting for $name {
            const CONTROL: $crate::Control = $crate::Control::Select {
                options: &[$first_value $(, $value)*],
            };
        }
    };
}
