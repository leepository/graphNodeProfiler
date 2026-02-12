use pyo3::prelude::*;

/// Profiling data for a single graph node.
#[pyclass]
#[derive(Clone, Debug)]
pub struct NodeProfile {
    #[pyo3(get, set)]
    pub name: String,
    #[pyo3(get, set)]
    pub start_time: f64,
    #[pyo3(get, set)]
    pub end_time: f64,
    #[pyo3(get, set)]
    pub duration_ms: f64,
    #[pyo3(get, set)]
    pub success: bool,
    #[pyo3(get, set)]
    pub error_message: Option<String>,
    #[pyo3(get, set)]
    pub is_slow: bool,
}

#[pymethods]
impl NodeProfile {
    #[new]
    #[pyo3(signature = (name, start_time, end_time, duration_ms, success, error_message=None, is_slow=false))]
    pub fn new(
        name: String,
        start_time: f64,
        end_time: f64,
        duration_ms: f64,
        success: bool,
        error_message: Option<String>,
        is_slow: bool,
    ) -> Self {
        NodeProfile {
            name,
            start_time,
            end_time,
            duration_ms,
            success,
            error_message,
            is_slow,
        }
    }

    fn __repr__(&self) -> String {
        let status = if self.success { "OK" } else { "FAIL" };
        let slow = if self.is_slow { " [SLOW]" } else { "" };
        format!(
            "NodeProfile('{}', {:.1}ms, {}{})",
            self.name, self.duration_ms, status, slow
        )
    }
}

/// Edge information in the graph.
#[pyclass]
#[derive(Clone, Debug)]
pub struct EdgeInfo {
    #[pyo3(get, set)]
    pub source: String,
    #[pyo3(get, set)]
    pub target: String,
    #[pyo3(get, set)]
    pub label: Option<String>,
    #[pyo3(get, set)]
    pub conditional: bool,
}

#[pymethods]
impl EdgeInfo {
    #[new]
    #[pyo3(signature = (source, target, label=None, conditional=false))]
    pub fn new(source: String, target: String, label: Option<String>, conditional: bool) -> Self {
        EdgeInfo {
            source,
            target,
            label,
            conditional,
        }
    }

    fn __repr__(&self) -> String {
        match &self.label {
            Some(l) => format!("EdgeInfo('{}' -> '{}', label='{}')", self.source, self.target, l),
            None => format!("EdgeInfo('{}' -> '{}')", self.source, self.target),
        }
    }
}
