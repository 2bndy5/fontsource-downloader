//! The `fontsource_downloader` Python module: the `fontsource_downloader`
//! crate's Python classes (its `pyo3` feature).

use fontsource_downloader::{
    FamilyCacheInfo, FontFileType, FontListCacheInfo, FontQuery, FontSourceClient,
    FontSourceFamily, FontSourceVariable, VariableAxis, VariableCacheInfo, Weight,
};
use pyo3::prelude::*;

/// A library to interface with Fontsource REST API.
#[pymodule(name = "fontsource_downloader")]
fn fontsource_downloader_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    pyo3_log::init();
    m.add_class::<FontFileType>()?;
    m.add_class::<FontQuery>()?;
    m.add_class::<Weight>()?;
    m.add_class::<FontSourceClient>()?;
    m.add_class::<FontListCacheInfo>()?;
    m.add_class::<FamilyCacheInfo>()?;
    m.add_class::<FontSourceFamily>()?;
    m.add_class::<VariableAxis>()?;
    m.add_class::<FontSourceVariable>()?;
    m.add_class::<VariableCacheInfo>()?;
    Ok(())
}
