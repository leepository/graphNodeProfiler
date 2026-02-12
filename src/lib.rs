mod html;
mod layout;
mod profile;

use std::fs;
use std::path::PathBuf;

use pyo3::prelude::*;
use pyo3::types::PyDict;

use profile::{EdgeInfo, NodeProfile};

/// Generate an HTML profiling report and write it to disk.
///
/// Returns the path to the generated HTML file.
#[pyfunction]
#[pyo3(signature = (graph_name, nodes, edges, all_node_names, total_duration_ms, slow_threshold_ms, output_dir))]
fn generate_report(
    graph_name: &str,
    nodes: Vec<NodeProfile>,
    edges: Vec<EdgeInfo>,
    all_node_names: Vec<String>,
    total_duration_ms: f64,
    slow_threshold_ms: f64,
    output_dir: &str,
) -> PyResult<String> {
    // Compute layout
    let (positions, routes, svg_width, svg_height) =
        layout::compute_layout(&nodes, &edges, &all_node_names);

    // Generate HTML
    let html_content = html::generate_html(
        graph_name,
        &nodes,
        &edges,
        &positions,
        &routes,
        total_duration_ms,
        slow_threshold_ms,
        svg_width,
        svg_height,
    );

    // Write to file
    let dir = PathBuf::from(output_dir);
    fs::create_dir_all(&dir).map_err(|e| {
        pyo3::exceptions::PyIOError::new_err(format!("Failed to create output directory: {}", e))
    })?;

    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let filename = format!("{}_{}.html", sanitize_filename(graph_name), timestamp);
    let filepath = dir.join(&filename);

    fs::write(&filepath, &html_content).map_err(|e| {
        pyo3::exceptions::PyIOError::new_err(format!("Failed to write report: {}", e))
    })?;

    // Also write a "latest" copy
    let latest_path = dir.join("latest.html");
    let _ = fs::write(&latest_path, &html_content);

    Ok(filepath.to_string_lossy().to_string())
}

/// Compute layout positions for nodes (for programmatic use).
#[pyfunction]
#[pyo3(signature = (nodes, edges, all_node_names))]
fn compute_layout_positions(
    py: Python<'_>,
    nodes: Vec<NodeProfile>,
    edges: Vec<EdgeInfo>,
    all_node_names: Vec<String>,
) -> PyResult<Vec<Py<PyDict>>> {
    let (positions, _routes, _w, _h) = layout::compute_layout(&nodes, &edges, &all_node_names);

    let mut result = Vec::new();
    for pos in &positions {
        let dict = PyDict::new_bound(py);
        dict.set_item("name", &pos.name)?;
        dict.set_item("x", pos.x)?;
        dict.set_item("y", pos.y)?;
        dict.set_item("width", pos.width)?;
        dict.set_item("height", pos.height)?;
        dict.set_item("layer", pos.layer)?;
        dict.set_item("is_special", pos.is_special)?;
        result.push(dict.into());
    }
    Ok(result)
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Python module definition.
#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<NodeProfile>()?;
    m.add_class::<EdgeInfo>()?;
    m.add_function(wrap_pyfunction!(generate_report, m)?)?;
    m.add_function(wrap_pyfunction!(compute_layout_positions, m)?)?;
    Ok(())
}
