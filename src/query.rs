use std::collections::{HashSet, hash_set::Iter};

use crate::error::{FontSourceError, Result};

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;
use serde::{Deserialize, Serialize};

/// A struct describing the desired font(s) to query.
///
#[cfg_attr(
    feature = "pyo3",
    pyclass(module = "fontsource_downloader", frozen, get_all, from_py_object)
)]
#[cfg_attr(
    not(feature = "pyo3"),
    doc = "Use [`QueryBuilder`] to construct a [`FontQuery`]."
)]
#[derive(Debug, Clone)]
pub struct FontQuery {
    family: String,
    style: HashSet<String>,
    weight: HashSet<Weight>,
    subset: HashSet<String>,
    pub(crate) file_type: HashSet<FontFileType>,
    pub(crate) variable: bool,
    pub(crate) append_variable_suffix: bool,
    pub(crate) axes: HashSet<String>,
}

impl Default for FontQuery {
    /// Create a default [`FontQuery`] with the following default values:
    ///
    /// - `family` = `"Roboto"`
    /// - `style` = `"normal"`
    /// - `weight` = [`Weight::Normal`]
    /// - `subset` = `"latin"`
    /// - `file_type` = [`FontFileType::Ttf`]
    /// - `variable` = `false`
    /// - `append_variable_suffix` = `false`
    /// - `axes` = empty
    fn default() -> Self {
        Self {
            family: String::from("Roboto"),
            style: HashSet::from_iter([String::from("normal")]),
            weight: HashSet::from_iter([Weight::default()]),
            subset: HashSet::from_iter([String::from("latin")]),
            file_type: HashSet::from_iter([FontFileType::default()]),
            variable: false,
            append_variable_suffix: false,
            axes: HashSet::new(),
        }
    }
}

/// A builder for constructing a [`FontQuery`].
///
/// # Example
/// ```rust
/// use fontsource_downloader::{QueryBuilder, FontFileType, Weight};
/// let query = QueryBuilder::new("Roboto")
///     .with_weight(Weight::from(400))
///     .with_weight(Weight::from(700))
///     .with_file_type(FontFileType::Woff2)
///     .with_file_type(FontFileType::Ttf)
///     .build();
/// assert_eq!(query.family(), "Roboto");
/// assert!(query.weights().any(|w| *w == Weight::Normal));
/// assert!(query.weights().any(|w| *w == Weight::Bold));
/// assert!(query.file_types().any(|t| *t == FontFileType::Woff2));
/// assert!(query.file_types().any(|t| *t == FontFileType::Ttf));
/// ```
#[derive(Debug, Default)]
pub struct QueryBuilder {
    family: String,
    style: HashSet<String>,
    weight: HashSet<Weight>,
    subset: HashSet<String>,
    file_type: HashSet<FontFileType>,
    variable: bool,
    append_variable_suffix: bool,
    axes: HashSet<String>,
}

impl From<FontQuery> for QueryBuilder {
    fn from(value: FontQuery) -> Self {
        Self::from(&value)
    }
}

impl From<&FontQuery> for QueryBuilder {
    fn from(value: &FontQuery) -> Self {
        Self {
            family: value.family.clone(),
            style: value.style.clone(),
            weight: value.weight.clone(),
            subset: value.subset.clone(),
            file_type: value.file_type.clone(),
            variable: value.variable,
            append_variable_suffix: value.append_variable_suffix,
            axes: value.axes.clone(),
        }
    }
}

impl QueryBuilder {
    /// Create a new [`QueryBuilder`] for the given font family (display name).
    pub fn new(family: &str) -> Self {
        Self {
            family: family.trim().to_string(),
            ..Default::default()
        }
    }

    /// Add a style to this query.
    ///
    /// The style will be normalized to "normal", "italic", or "oblique"
    /// (case-insensitive, with leading/trailing whitespace stripped).
    ///
    /// If not specified, the default style is "normal".
    pub fn with_style(self, style: &str) -> Self {
        let mut styles = self.style;
        styles.insert(Self::normalized_style(style).to_string());
        Self {
            style: styles,
            ..self
        }
    }

    fn normalized_style(style: &str) -> &'static str {
        let style = style.trim();
        if style.eq_ignore_ascii_case("italic") {
            return "italic";
        } else if style.eq_ignore_ascii_case("oblique") {
            return "oblique";
        }
        "normal"
    }

    /// Add a weight to this query.
    ///
    /// If not specified, the default weight is [`Weight::Normal`]
    /// (or `Weight::from(400)`).
    pub fn with_weight(self, weight: Weight) -> Self {
        let mut weights = self.weight;
        weights.insert(weight);
        Self {
            weight: weights,
            ..self
        }
    }

    /// Add a subset to this query.
    ///
    /// The subset will be normalized by trimming surrounding whitespace.
    /// If the resulting string is empty (or never specified),
    /// it will default to "latin".
    pub fn with_subset(self, subset: &str) -> Self {
        let mut subsets = self.subset;
        subsets.insert(Self::normalized_subset(subset).to_string());
        Self {
            subset: subsets,
            ..self
        }
    }

    fn normalized_subset(subset: &str) -> &str {
        let result = subset.trim();
        if !result.is_empty() { result } else { "latin" }
    }

    /// Add a file type to this query.
    ///
    /// If not specified, the default file type is [`FontFileType::Ttf`].
    pub fn with_file_type(self, file_type: FontFileType) -> Self {
        let mut file_types = self.file_type;
        file_types.insert(file_type);
        Self {
            file_type: file_types,
            ..self
        }
    }

    /// Set whether to download / synthesize a variable font.
    ///
    /// If `true`, the query will target the variable font package/files.
    /// Default is `false`.
    pub fn with_variable(self, variable: bool) -> Self {
        Self { variable, ..self }
    }

    /// Set whether to append `" Variable"` to the font-family in generated CSS
    /// if the family name does not already end with `" Variable"` (case-insensitive).
    ///
    /// Default is `false`.
    pub fn with_variable_suffix(self, append_variable_suffix: bool) -> Self {
        Self {
            append_variable_suffix,
            ..self
        }
    }

    /// Add a targeted variable font axis (e.g. "wght", "wdth", "slnt", "opsz", "full").
    ///
    /// If no axes are specified when `variable` is `true`, it defaults to targeting "wght".
    pub fn with_axis(self, axis: &str) -> Self {
        let mut axes = self.axes;
        axes.insert(axis.trim().to_lowercase());
        Self { axes, ..self }
    }

    /// Add multiple targeted variable font axes.
    ///
    /// Multiple registered standard axes use Fontsource's `"standard"` resource when the
    /// family publishes all selected axes. Combinations that include custom axes are rejected
    /// because the API metadata does not confirm a combined resource for them.
    pub fn with_axes<I, S>(self, axes: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut target_axes = self.axes;
        for axis in axes {
            target_axes.insert(axis.as_ref().trim().to_lowercase());
        }
        Self {
            axes: target_axes,
            ..self
        }
    }

    /// Build the [`FontQuery`] from this builder.
    ///
    /// This applies default values for any fields that were not set.
    /// See [`FontQuery::default()`] for the default values.
    pub fn build(self) -> FontQuery {
        // Ensure that at least one style, weight, subset, and file type is specified
        let style = if self.style.is_empty() {
            HashSet::from_iter(["normal".to_string()])
        } else {
            self.style
        };
        let weight = if self.weight.is_empty() {
            HashSet::from_iter([Weight::Normal])
        } else {
            self.weight
        };
        let subset = if self.subset.is_empty() {
            HashSet::from_iter(["latin".to_string()])
        } else {
            self.subset
        };
        let file_type = if self.file_type.is_empty() {
            if self.variable {
                HashSet::from_iter([FontFileType::Woff2])
            } else {
                HashSet::from_iter([FontFileType::Ttf])
            }
        } else {
            self.file_type
        };
        let axes = if self.variable && self.axes.is_empty() {
            HashSet::from_iter(["wght".to_string()])
        } else {
            self.axes
        };
        FontQuery {
            family: self.family,
            style,
            weight,
            subset,
            file_type,
            variable: self.variable,
            append_variable_suffix: self.append_variable_suffix,
            axes,
        }
    }
}

impl FontQuery {
    /// The font family's display name.
    pub fn family(&self) -> &str {
        &self.family
    }

    /// Return an iterator over the styles in this query.
    pub fn styles(&self) -> Iter<'_, String> {
        self.style.iter()
    }

    /// An iterator over the weights in this query.
    pub fn weights(&self) -> Iter<'_, Weight> {
        self.weight.iter()
    }

    /// An iterator over the subsets in this query.
    pub fn subsets(&self) -> Iter<'_, String> {
        self.subset.iter()
    }

    /// An iterator over the file types in this query.
    pub fn file_types(&'_ self) -> Iter<'_, FontFileType> {
        self.file_type.iter()
    }

    /// Whether this query targets variable fonts.
    pub fn is_variable(&self) -> bool {
        self.variable
    }

    /// Whether to append `" Variable"` suffix to the family name in synthesized CSS.
    pub fn append_variable_suffix(&self) -> bool {
        self.append_variable_suffix
    }

    /// An iterator over the targeted variable axes in this query.
    pub fn axes(&self) -> Iter<'_, String> {
        self.axes.iter()
    }

    pub(crate) fn variable_resource_axis(
        &self,
        available_axes: &HashSet<String>,
        axis_registry: Option<&HashSet<String>>,
    ) -> Result<String> {
        const STANDARD_AXES: [&str; 5] = ["ital", "opsz", "slnt", "wght", "wdth"];

        if self.axes.contains("full") {
            return Ok("full".to_string());
        }

        let mut axes = self
            .axes
            .iter()
            .filter(|axis| axis.as_str() != "standard")
            .cloned()
            .collect::<Vec<_>>();
        axes.sort();

        if axes.is_empty() && !self.axes.contains("standard") {
            return Ok("wght".to_string());
        }

        let published_standard_axes = axis_registry.map(|registry| {
            available_axes
                .iter()
                .filter(|axis| {
                    STANDARD_AXES.contains(&axis.as_str())
                        && registry
                            .iter()
                            .any(|registered| registered.eq_ignore_ascii_case(axis))
                })
                .cloned()
                .collect::<HashSet<_>>()
        });
        let is_published_standard_axis = |axis: &str| {
            published_standard_axes
                .as_ref()
                .is_some_and(|published| published.contains(&axis.to_lowercase()))
        };
        let all_axes_are_published_standard =
            !axes.is_empty() && axes.iter().all(|axis| is_published_standard_axis(axis));

        if self.axes.contains("standard") {
            if axes.is_empty() {
                if published_standard_axes
                    .as_ref()
                    .is_some_and(|published| !published.is_empty())
                {
                    return Ok("standard".to_string());
                }
            } else if all_axes_are_published_standard {
                return Ok("standard".to_string());
            }
        } else if axes.len() == 1 {
            return Ok(axes.remove(0));
        } else if all_axes_are_published_standard {
            return Ok("standard".to_string());
        }

        Err(FontSourceError::FontVariantNotAvailable {
            family: self.family.clone(),
            field: "axes",
            requested_value: if axes.is_empty() {
                "standard".to_string()
            } else {
                axes.join(",")
            },
        })
    }

    pub(crate) fn requires_axis_registry(&self) -> bool {
        if self.axes.contains("full") {
            return false;
        }
        self.axes.contains("standard")
            || self
                .axes
                .iter()
                .filter(|axis| axis.as_str() != "standard")
                .count()
                > 1
    }

    pub(crate) fn validate_variable_file_type(&self) -> Result<()> {
        if self.file_type.contains(&FontFileType::Woff2) {
            return Ok(());
        }
        Err(FontSourceError::FontVariantNotAvailable {
            family: self.family.clone(),
            field: "file_type",
            requested_value: self
                .file_types()
                .map(FontFileType::extension)
                .collect::<Vec<&str>>()
                .join(","),
        })
    }

    pub(crate) fn filter_subsets<'a>(&'a self, available: &[String]) -> Vec<&'a String> {
        self.subsets().filter(|v| available.contains(v)).collect()
    }

    pub(crate) fn filter_styles<'a>(&'a self, available: &[String]) -> Vec<&'a String> {
        self.styles().filter(|v| available.contains(v)).collect()
    }

    pub(crate) fn filter_weights(&self, available: &[u16]) -> Vec<u16> {
        self.weights()
            .filter_map(|v| {
                let int_weight: u16 = (*v).into();
                if available.contains(&int_weight) {
                    Some(int_weight)
                } else {
                    None
                }
            })
            .collect()
    }
}

#[cfg(feature = "pyo3")]
#[pymethods]
impl FontQuery {
    /// Create a new `FontQuery` with the given parameters.
    ///
    /// Required parameter `family` is the display name of the font family to query.
    ///
    /// Optional parameter defaults are as follows:
    ///
    /// - ``styles=["normal"]``
    /// - ``weights=[Weight(400)]``
    /// - ``subsets=["latin"]``
    /// - ``file_types=[FontFileType.Ttf]`` (or ``[FontFileType.Woff2]`` if ``variable=True``)
    /// - ``variable=False``
    /// - ``append_variable_suffix=False``
    /// - ``axes=["wght"]`` (if ``variable=True``)
    #[new]
    #[pyo3(
        signature = (family, styles=None, weights=None, subsets=None, file_types=None, variable=false, append_variable_suffix=false, axes=None),
        text_signature = "(family: str, styles: list[str] | None = None, weights: list[Weight] | None = None, subsets: list[str] | None = None, file_types: list[FontFileType] | None = None, variable: bool = False, append_variable_suffix: bool = False, axes: list[str] | None = None) -> FontQuery"
    )]
    #[allow(clippy::too_many_arguments)]
    pub fn new_py(
        family: String,
        styles: Option<Vec<String>>,
        weights: Option<Vec<Weight>>,
        subsets: Option<Vec<String>>,
        file_types: Option<Vec<FontFileType>>,
        variable: bool,
        append_variable_suffix: bool,
        axes: Option<Vec<String>>,
    ) -> Self {
        let mut result = QueryBuilder::new(&family)
            .with_variable(variable)
            .with_variable_suffix(append_variable_suffix);
        if let Some(styles) = styles {
            for style in styles {
                result = result.with_style(&style);
            }
        }
        if let Some(weight) = weights {
            for weight in weight {
                result = result.with_weight(weight);
            }
        }
        if let Some(subsets) = subsets {
            for subset in subsets {
                result = result.with_subset(&subset);
            }
        }
        if let Some(file_types) = file_types {
            for file_type in file_types {
                result = result.with_file_type(file_type);
            }
        }
        if let Some(axes) = axes {
            for axis in axes {
                result = result.with_axis(&axis);
            }
        }
        result.build()
    }

    /// The font family's display name.
    #[getter]
    pub fn get_family(&self) -> &str {
        &self.family
    }

    /// A ``list`` of the styles in this query.
    #[getter]
    pub fn get_styles(&self) -> Vec<String> {
        self.styles().cloned().collect()
    }

    /// A ``list`` of the weights in this query.
    #[getter]
    pub fn get_weights(&self) -> Vec<Weight> {
        self.weights().cloned().collect()
    }

    /// A ``list`` of the subsets in this query.
    #[getter]
    pub fn get_subsets(&self) -> Vec<String> {
        self.subsets().cloned().collect()
    }

    /// A ``list`` of the file types in this query.
    #[getter]
    pub fn get_file_types(&self) -> Vec<FontFileType> {
        self.file_types().cloned().collect()
    }

    /// Whether this query targets variable fonts.
    #[getter]
    pub fn get_variable(&self) -> bool {
        self.variable
    }

    /// Whether to append `" Variable"` suffix to the family name in synthesized CSS.
    #[getter]
    pub fn get_append_variable_suffix(&self) -> bool {
        self.append_variable_suffix
    }

    /// A ``list`` of the targeted variable axes in this query.
    #[getter]
    pub fn get_axes(&self) -> Vec<String> {
        self.axes.iter().cloned().collect()
    }
}

/// An enum representing supported downloadable font file types.
#[cfg_attr(
    feature = "pyo3",
    pyclass(module = "fontsource_downloader", eq, from_py_object)
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(missing_docs)]
pub enum FontFileType {
    Woff2,
    Woff,
    #[default]
    Ttf,
}

impl FontFileType {
    pub(crate) fn extension(&self) -> &'static str {
        match self {
            FontFileType::Woff2 => "woff2",
            FontFileType::Woff => "woff",
            FontFileType::Ttf => "ttf",
        }
    }
}

#[cfg(feature = "pyo3")]
#[cfg_attr(feature = "pyo3", pymethods)]
impl FontFileType {
    /// Return the file-extension representation of this ``FontFileType``.
    pub fn __str__(&self) -> &'static str {
        self.extension()
    }
}

/// An enum representing the standard font weights.
#[cfg_attr(
    feature = "pyo3",
    pyclass(module = "fontsource_downloader", eq_int, eq, from_py_object)
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
#[allow(missing_docs)]
pub enum Weight {
    Thin = 100,
    ExtraLight = 200,
    Light = 300,
    #[default]
    Normal = 400,
    Medium = 500,
    SemiBold = 600,
    Bold = 700,
    ExtraBold = 800,
    Black = 900,
}

impl From<Weight> for u16 {
    fn from(value: Weight) -> Self {
        value as u16
    }
}

impl From<&Weight> for u16 {
    fn from(value: &Weight) -> Self {
        (*value).into()
    }
}

impl From<u16> for Weight {
    fn from(value: u16) -> Self {
        // Round to nearest hundred
        let value = (value.clamp(100, 900) / 100) * 100;
        match value {
            100 => Weight::Thin,
            200 => Weight::ExtraLight,
            300 => Weight::Light,
            500 => Weight::Medium,
            600 => Weight::SemiBold,
            700 => Weight::Bold,
            800 => Weight::ExtraBold,
            900 => Weight::Black,
            _ => Weight::Normal, // Default to Normal for non-standard weights
        }
    }
}

#[cfg(feature = "pyo3")]
#[cfg_attr(feature = "pyo3", pymethods)]
impl Weight {
    /// Create a new ``Weight`` from a given integer value.
    ///
    /// The value will be rounded to the nearest standard weight (100, 200, ..., 900).
    #[new]
    #[pyo3(signature = (value), text_signature = "(value: int) -> Weight")]
    pub fn new(value: i32) -> Self {
        (value.clamp(100, 900) as u16).into()
    }

    /// Get the integer value of this ``Weight``.
    pub fn __int__(&self) -> u16 {
        (*self).into()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn weight_conversion() {
        assert_eq!(Weight::from(50), Weight::Thin); // Clamped to 100
        assert_eq!(Weight::from(256), Weight::ExtraLight);
        assert_eq!(Weight::from(322), Weight::Light);
        assert_eq!(Weight::from(404), Weight::Normal);
        assert_eq!(Weight::from(555), Weight::Medium);
        assert_eq!(Weight::from(666), Weight::SemiBold);
        assert_eq!(Weight::from(750), Weight::Bold);
        assert_eq!(Weight::from(888), Weight::ExtraBold);
        assert_eq!(Weight::from(950), Weight::Black); // Clamped to 900

        assert_eq!(u16::from(Weight::Thin), 100);
        assert_eq!(u16::from(Weight::ExtraLight), 200);
        assert_eq!(u16::from(Weight::Light), 300);
        assert_eq!(u16::from(Weight::Normal), 400);
        assert_eq!(u16::from(Weight::Medium), 500);
        assert_eq!(u16::from(Weight::SemiBold), 600);
        assert_eq!(u16::from(Weight::Bold), 700);
        assert_eq!(u16::from(Weight::ExtraBold), 800);
        assert_eq!(u16::from(Weight::Black), 900);

        let weight_ref = &Weight::Medium;
        assert_eq!(u16::from(weight_ref), 500);
    }

    #[test]
    fn font_query_defaults() {
        let mut query = QueryBuilder::new("Roboto")
            .with_subset("") // Override default subset to test normalized_subset method
            .with_style(" Italic  ")
            .build(); // Test trimming and case insensitivity
        assert_eq!(query.family, "Roboto");
        assert_eq!(query.styles().collect::<Vec<&String>>(), vec!["italic"]);
        assert_eq!(
            query.weights().collect::<Vec<&Weight>>(),
            vec![&Weight::Normal]
        );
        assert_eq!(
            query.file_types().collect::<Vec<&FontFileType>>(),
            vec![&FontFileType::Ttf]
        );
        assert_eq!(query.subsets().collect::<Vec<&String>>(), vec!["latin"]);

        query = QueryBuilder::from(query)
            .with_subset(" cyrillic ")
            .with_style("Oblique")
            .build();
        let subsets = query.subsets().map(|v| v.as_str()).collect::<Vec<&str>>();
        assert!(subsets.contains(&"latin"));
        assert!(subsets.contains(&"cyrillic"));
        let styles = query.styles().map(|v| v.as_str()).collect::<Vec<&str>>();
        assert!(styles.contains(&"italic"));
        assert!(styles.contains(&"oblique"));

        let default_query = QueryBuilder::new(&query.family).build();
        assert_eq!(default_query.family(), "Roboto");
        assert_eq!(
            default_query.styles().collect::<Vec<&String>>(),
            vec!["normal"]
        );
        assert_eq!(
            default_query.weights().collect::<Vec<&Weight>>(),
            vec![&Weight::Normal]
        );
        assert_eq!(
            default_query.file_types().collect::<Vec<&FontFileType>>(),
            vec![&FontFileType::Ttf]
        );
        assert_eq!(
            default_query.subsets().collect::<Vec<&String>>(),
            vec!["latin"]
        );
        assert!(!default_query.is_variable());
        assert!(!default_query.append_variable_suffix());
        assert!(default_query.axes().collect::<Vec<&String>>().is_empty());
    }

    #[test]
    fn font_query_default_trait() {
        let query = FontQuery::default();

        assert_eq!(query.family(), "Roboto");
        assert_eq!(
            query.styles().map(String::as_str).collect::<Vec<_>>(),
            vec!["normal"]
        );
        assert_eq!(
            query.weights().copied().collect::<Vec<_>>(),
            vec![Weight::Normal]
        );
        assert_eq!(
            query.subsets().map(String::as_str).collect::<Vec<_>>(),
            vec!["latin"]
        );
        assert_eq!(
            query.file_types().copied().collect::<Vec<_>>(),
            vec![FontFileType::Ttf]
        );
        assert!(!query.is_variable());
        assert!(!query.append_variable_suffix());
        assert!(query.axes().next().is_none());
    }

    #[test]
    fn variable_query_builder() {
        let query = QueryBuilder::new("Inter")
            .with_variable(true)
            .with_variable_suffix(true)
            .with_axis("slnt")
            .with_axes(["wght", "wdth"])
            .build();

        assert!(query.is_variable());
        assert!(query.append_variable_suffix());
        assert_eq!(
            query.file_types().collect::<Vec<&FontFileType>>(),
            vec![&FontFileType::Woff2]
        );
        let axes: HashSet<&str> = query.axes().map(|s| s.as_str()).collect();
        assert!(axes.contains("slnt"));
        assert!(axes.contains("wght"));
        assert!(axes.contains("wdth"));

        // Default axes when variable is true but no axes specified
        let default_var = QueryBuilder::new("Inter").with_variable(true).build();
        assert!(default_var.is_variable());
        let def_axes: Vec<&str> = default_var.axes().map(|s| s.as_str()).collect();
        assert_eq!(def_axes, vec!["wght"]);
        assert_eq!(
            default_var.file_types().collect::<Vec<&FontFileType>>(),
            vec![&FontFileType::Woff2]
        );
    }

    #[test]
    fn variable_resource_axis_selection() {
        let available_axes = HashSet::from([
            "ital".to_string(),
            "opsz".to_string(),
            "wght".to_string(),
            "wdth".to_string(),
            "grad".to_string(),
        ]);
        let axis_registry = HashSet::from([
            "ital".to_string(),
            "opsz".to_string(),
            "slnt".to_string(),
            "wght".to_string(),
            "wdth".to_string(),
            "GRAD".to_string(),
        ]);
        let query = FontQuery::default();
        assert_eq!(
            query.variable_resource_axis(&available_axes, None).unwrap(),
            "wght"
        );

        let query = QueryBuilder::new("Inter")
            .with_variable(true)
            .with_axis("wdth")
            .build();
        assert_eq!(
            query.variable_resource_axis(&available_axes, None).unwrap(),
            "wdth"
        );

        let query = QueryBuilder::new("Inter")
            .with_variable(true)
            .with_axes(["wght", "wdth", "ital"])
            .build();
        assert_eq!(
            query
                .variable_resource_axis(&available_axes, Some(&axis_registry))
                .unwrap(),
            "standard"
        );

        let query = QueryBuilder::new("Inter")
            .with_variable(true)
            .with_axes(["wght", "GRAD"])
            .build();
        assert!(matches!(
            query.variable_resource_axis(&available_axes, Some(&axis_registry)),
            Err(FontSourceError::FontVariantNotAvailable { field: "axes", .. })
        ));

        let query = QueryBuilder::new("Inter")
            .with_variable(true)
            .with_axes(["wght", "standard"])
            .build();
        assert_eq!(
            query
                .variable_resource_axis(&available_axes, Some(&axis_registry))
                .unwrap(),
            "standard"
        );

        let query = QueryBuilder::new("Inter")
            .with_variable(true)
            .with_axis("standard")
            .build();
        assert_eq!(
            query
                .variable_resource_axis(&available_axes, Some(&axis_registry))
                .unwrap(),
            "standard"
        );

        let custom_only_axes = HashSet::from(["grad".to_string()]);
        let err = query
            .variable_resource_axis(&custom_only_axes, Some(&axis_registry))
            .unwrap_err();
        assert!(matches!(
            err,
            FontSourceError::FontVariantNotAvailable {
                field: "axes",
                requested_value,
                ..
            } if requested_value == "standard"
        ));

        let unavailable_standard_axis = HashSet::from(["ital".to_string()]);
        let query = QueryBuilder::new("Inter")
            .with_variable(true)
            .with_axes(["wght", "wdth"])
            .build();
        assert!(matches!(
            query.variable_resource_axis(&unavailable_standard_axis, Some(&axis_registry)),
            Err(FontSourceError::FontVariantNotAvailable { field: "axes", .. })
        ));
    }
}
