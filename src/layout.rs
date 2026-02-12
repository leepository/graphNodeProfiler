use std::collections::{HashMap, HashSet, VecDeque};

use crate::profile::{EdgeInfo, NodeProfile};

const NODE_WIDTH: f64 = 260.0;
const NODE_HEIGHT: f64 = 180.0;
const SPECIAL_NODE_WIDTH: f64 = 100.0;
const SPECIAL_NODE_HEIGHT: f64 = 44.0;
const H_GAP: f64 = 120.0;
const V_GAP: f64 = 40.0;
const MARGIN: f64 = 60.0;

/// Computed position of a node in the layout.
#[derive(Clone, Debug)]
pub struct NodePosition {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub is_special: bool,
    pub layer: usize,
    pub order_in_layer: usize,
}

/// Computed route of an edge.
#[derive(Clone, Debug)]
pub struct EdgeRoute {
    pub source: String,
    pub target: String,
    pub source_x: f64,
    pub source_y: f64,
    pub target_x: f64,
    pub target_y: f64,
    pub label: Option<String>,
    pub conditional: bool,
}

fn is_special_node(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == "__start__" || lower == "__end__" || lower == "start" || lower == "end"
}

fn is_start_node(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == "__start__" || lower == "start"
}

/// Compute a layered graph layout using a simplified Sugiyama algorithm.
///
/// Returns (node_positions, edge_routes, total_width, total_height).
pub fn compute_layout(
    profiles: &[NodeProfile],
    edges: &[EdgeInfo],
    all_node_names: &[String],
) -> (Vec<NodePosition>, Vec<EdgeRoute>, f64, f64) {
    // Collect all unique node names
    let mut node_set: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for name in all_node_names {
        if seen.insert(name.clone()) {
            node_set.push(name.clone());
        }
    }
    for p in profiles {
        if seen.insert(p.name.clone()) {
            node_set.push(p.name.clone());
        }
    }

    if node_set.is_empty() {
        return (vec![], vec![], 0.0, 0.0);
    }

    // Build adjacency lists
    let mut outgoing: HashMap<String, Vec<String>> = HashMap::new();
    let mut incoming: HashMap<String, Vec<String>> = HashMap::new();
    for n in &node_set {
        outgoing.entry(n.clone()).or_default();
        incoming.entry(n.clone()).or_default();
    }
    for e in edges {
        if seen.contains(&e.source) && seen.contains(&e.target) {
            outgoing.entry(e.source.clone()).or_default().push(e.target.clone());
            incoming.entry(e.target.clone()).or_default().push(e.source.clone());
        }
    }

    // Layer assignment using longest path from sources
    let layers = assign_layers(&node_set, &outgoing, &incoming);

    // Group nodes by layer
    let max_layer = layers.values().copied().max().unwrap_or(0);
    let mut layer_groups: Vec<Vec<String>> = vec![vec![]; max_layer + 1];
    for (name, &layer) in &layers {
        layer_groups[layer].push(name.clone());
    }

    // Order nodes within layers (barycenter heuristic)
    order_within_layers(&mut layer_groups, &outgoing, &incoming, &layers);

    // Compute positions
    let mut positions: Vec<NodePosition> = Vec::new();
    let mut name_to_pos: HashMap<String, (f64, f64, f64, f64)> = HashMap::new();

    // First pass: compute max layer height for vertical centering
    let mut layer_heights: Vec<f64> = vec![0.0; max_layer + 1];
    for (layer_idx, group) in layer_groups.iter().enumerate() {
        let mut h = 0.0;
        for (i, name) in group.iter().enumerate() {
            let node_h = if is_special_node(name) {
                SPECIAL_NODE_HEIGHT
            } else {
                NODE_HEIGHT
            };
            h += node_h;
            if i > 0 {
                h += V_GAP;
            }
        }
        layer_heights[layer_idx] = h;
    }
    let max_height = layer_heights.iter().cloned().fold(0.0_f64, f64::max);

    // Second pass: assign coordinates
    for (layer_idx, group) in layer_groups.iter().enumerate() {
        let layer_h = layer_heights[layer_idx];
        let y_offset = (max_height - layer_h) / 2.0;
        let mut current_y = MARGIN + y_offset;

        for (order, name) in group.iter().enumerate() {
            let special = is_special_node(name);
            let w = if special { SPECIAL_NODE_WIDTH } else { NODE_WIDTH };
            let h = if special { SPECIAL_NODE_HEIGHT } else { NODE_HEIGHT };
            let x = MARGIN + layer_idx as f64 * (NODE_WIDTH + H_GAP);

            // Center special nodes horizontally within their layer width
            let x = if special {
                x + (NODE_WIDTH - SPECIAL_NODE_WIDTH) / 2.0
            } else {
                x
            };

            name_to_pos.insert(name.clone(), (x, current_y, w, h));
            positions.push(NodePosition {
                name: name.clone(),
                x,
                y: current_y,
                width: w,
                height: h,
                is_special: special,
                layer: layer_idx,
                order_in_layer: order,
            });

            current_y += h + V_GAP;
        }
    }

    // Route edges
    let mut routes: Vec<EdgeRoute> = Vec::new();
    for e in edges {
        if let (Some(&(sx, sy, sw, sh)), Some(&(tx, ty, _tw, th))) =
            (name_to_pos.get(&e.source), name_to_pos.get(&e.target))
        {
            let src_x = sx + sw;
            let src_y = sy + sh / 2.0;
            let tgt_x = tx;
            let tgt_y = ty + th / 2.0;

            routes.push(EdgeRoute {
                source: e.source.clone(),
                target: e.target.clone(),
                source_x: src_x,
                source_y: src_y,
                target_x: tgt_x,
                target_y: tgt_y,
                label: e.label.clone(),
                conditional: e.conditional,
            });
        }
    }

    // Total dimensions
    let total_width = MARGIN * 2.0 + (max_layer + 1) as f64 * (NODE_WIDTH + H_GAP) - H_GAP;
    let total_height = MARGIN * 2.0 + max_height;

    (positions, routes, total_width, total_height)
}

/// Assign layers using longest path from source nodes.
fn assign_layers(
    nodes: &[String],
    outgoing: &HashMap<String, Vec<String>>,
    incoming: &HashMap<String, Vec<String>>,
) -> HashMap<String, usize> {
    let mut layers: HashMap<String, usize> = HashMap::new();

    // Find source nodes (no incoming edges)
    let mut sources: Vec<String> = Vec::new();
    for n in nodes {
        if incoming.get(n).map_or(true, |v| v.is_empty()) {
            sources.push(n.clone());
        }
    }

    // If no source found, pick __start__ or first node
    if sources.is_empty() {
        if let Some(start) = nodes.iter().find(|n| is_start_node(n)) {
            sources.push(start.clone());
        } else if let Some(first) = nodes.first() {
            sources.push(first.clone());
        }
    }

    // BFS to assign layers
    let mut queue: VecDeque<String> = VecDeque::new();
    for s in &sources {
        layers.insert(s.clone(), 0);
        queue.push_back(s.clone());
    }

    while let Some(node) = queue.pop_front() {
        let current_layer = layers[&node];
        if let Some(neighbors) = outgoing.get(&node) {
            for next in neighbors {
                let new_layer = current_layer + 1;
                let existing = layers.get(next).copied().unwrap_or(0);
                if new_layer > existing || !layers.contains_key(next) {
                    layers.insert(next.clone(), new_layer);
                    queue.push_back(next.clone());
                }
            }
        }
    }

    // Assign layer 0 to any unassigned nodes
    for n in nodes {
        layers.entry(n.clone()).or_insert(0);
    }

    layers
}

/// Order nodes within layers using the barycenter heuristic.
fn order_within_layers(
    layer_groups: &mut [Vec<String>],
    outgoing: &HashMap<String, Vec<String>>,
    incoming: &HashMap<String, Vec<String>>,
    layers: &HashMap<String, usize>,
) {
    // Build position lookup
    let num_layers = layer_groups.len();
    if num_layers <= 1 {
        return;
    }

    // Multiple sweeps for better results
    for _sweep in 0..4 {
        // Forward sweep
        for layer_idx in 1..num_layers {
            let prev_positions: HashMap<String, usize> = layer_groups[layer_idx - 1]
                .iter()
                .enumerate()
                .map(|(i, n)| (n.clone(), i))
                .collect();

            let mut barycenters: Vec<(String, f64)> = Vec::new();
            for name in &layer_groups[layer_idx] {
                if let Some(preds) = incoming.get(name) {
                    let positions: Vec<f64> = preds
                        .iter()
                        .filter_map(|p| {
                            if layers.get(p).copied() == Some(layer_idx - 1) {
                                prev_positions.get(p).map(|&pos| pos as f64)
                            } else {
                                None
                            }
                        })
                        .collect();
                    if positions.is_empty() {
                        barycenters.push((name.clone(), f64::MAX));
                    } else {
                        let avg = positions.iter().sum::<f64>() / positions.len() as f64;
                        barycenters.push((name.clone(), avg));
                    }
                } else {
                    barycenters.push((name.clone(), f64::MAX));
                }
            }

            barycenters.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            layer_groups[layer_idx] = barycenters.into_iter().map(|(n, _)| n).collect();
        }

        // Backward sweep
        for layer_idx in (0..num_layers - 1).rev() {
            let next_positions: HashMap<String, usize> = layer_groups[layer_idx + 1]
                .iter()
                .enumerate()
                .map(|(i, n)| (n.clone(), i))
                .collect();

            let mut barycenters: Vec<(String, f64)> = Vec::new();
            for name in &layer_groups[layer_idx] {
                if let Some(succs) = outgoing.get(name) {
                    let positions: Vec<f64> = succs
                        .iter()
                        .filter_map(|s| {
                            if layers.get(s).copied() == Some(layer_idx + 1) {
                                next_positions.get(s).map(|&pos| pos as f64)
                            } else {
                                None
                            }
                        })
                        .collect();
                    if positions.is_empty() {
                        barycenters.push((name.clone(), f64::MAX));
                    } else {
                        let avg = positions.iter().sum::<f64>() / positions.len() as f64;
                        barycenters.push((name.clone(), avg));
                    }
                } else {
                    barycenters.push((name.clone(), f64::MAX));
                }
            }

            barycenters.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            layer_groups[layer_idx] = barycenters.into_iter().map(|(n, _)| n).collect();
        }
    }
}
