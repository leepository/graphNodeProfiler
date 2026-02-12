use std::collections::HashMap;
use std::fmt::Write;

use crate::layout::{EdgeRoute, NodePosition};
use crate::profile::{EdgeInfo, NodeProfile};

/// Generate an HTML report with an SVG node graph visualization.
pub fn generate_html(
    graph_name: &str,
    profiles: &[NodeProfile],
    edges: &[EdgeInfo],
    positions: &[NodePosition],
    routes: &[EdgeRoute],
    total_duration_ms: f64,
    slow_threshold_ms: f64,
    svg_width: f64,
    svg_height: f64,
) -> String {
    let profile_map: HashMap<&str, &NodeProfile> =
        profiles.iter().map(|p| (p.name.as_str(), p)).collect();

    let failed_count = profiles.iter().filter(|p| !p.success).count();
    let slow_count = profiles.iter().filter(|p| p.is_slow).count();

    let mut html = String::with_capacity(64 * 1024);

    write_head(&mut html, graph_name);
    write_summary_bar(
        &mut html,
        graph_name,
        profiles.len(),
        failed_count,
        slow_count,
        total_duration_ms,
    );
    write_graph_section(
        &mut html,
        &profile_map,
        edges,
        positions,
        routes,
        slow_threshold_ms,
        svg_width,
        svg_height,
    );
    write_detail_table(&mut html, profiles);
    write_footer_scripts(&mut html);

    let _ = write!(html, "</body>\n</html>\n");
    html
}

fn write_head(html: &mut String, graph_name: &str) {
    let _ = write!(
        html,
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Profile: {graph_name}</title>
<style>
* {{ margin: 0; padding: 0; box-sizing: border-box; }}
body {{
    background: #1a1a1a;
    color: #d4d4d4;
    font-family: 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif;
    overflow-x: hidden;
}}
.summary-bar {{
    background: #252525;
    border-bottom: 1px solid #3a3a3a;
    padding: 16px 24px;
    display: flex;
    align-items: center;
    gap: 32px;
    flex-wrap: wrap;
}}
.summary-bar h1 {{
    font-size: 18px;
    font-weight: 600;
    color: #e0e0e0;
    white-space: nowrap;
}}
.summary-bar .graph-name {{
    color: #7ec8e3;
    font-weight: 400;
    margin-left: 8px;
}}
.stat {{
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
}}
.stat .label {{ color: #888; }}
.stat .value {{ color: #e0e0e0; font-weight: 600; }}
.stat .value.fail {{ color: #e85d5d; }}
.stat .value.slow {{ color: #e8a94d; }}
.stat .value.ok {{ color: #6bc96b; }}
.graph-section {{
    padding: 20px;
    overflow: hidden;
    position: relative;
}}
.graph-container {{
    width: 100%;
    overflow: auto;
    background: #222;
    border-radius: 8px;
    border: 1px solid #333;
    cursor: grab;
    position: relative;
}}
.graph-container:active {{ cursor: grabbing; }}
.graph-container svg {{
    display: block;
    min-width: 100%;
}}
.table-section {{
    padding: 0 24px 40px;
}}
.table-section h2 {{
    font-size: 15px;
    font-weight: 600;
    color: #bbb;
    margin-bottom: 12px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
}}
table {{
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
    background: #252525;
    border-radius: 8px;
    overflow: hidden;
}}
thead th {{
    background: #2d2d2d;
    padding: 10px 14px;
    text-align: left;
    color: #999;
    font-weight: 500;
    text-transform: uppercase;
    font-size: 11px;
    letter-spacing: 0.04em;
    border-bottom: 1px solid #3a3a3a;
}}
tbody td {{
    padding: 9px 14px;
    border-bottom: 1px solid #2f2f2f;
    color: #ccc;
}}
tbody tr:hover {{ background: #2a2a2a; }}
.status-ok {{ color: #6bc96b; font-weight: 600; }}
.status-fail {{ color: #e85d5d; font-weight: 600; }}
.badge-slow {{
    display: inline-block;
    background: #5c4a1e;
    color: #e8a94d;
    padding: 2px 8px;
    border-radius: 4px;
    font-size: 11px;
    font-weight: 600;
    margin-left: 6px;
}}
.badge-fail {{
    display: inline-block;
    background: #4a1e1e;
    color: #e85d5d;
    padding: 2px 8px;
    border-radius: 4px;
    font-size: 11px;
    font-weight: 600;
    margin-left: 6px;
}}
.error-cell {{
    color: #c96b6b;
    font-size: 12px;
    max-width: 300px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}}
.toolbar {{
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-bottom: 8px;
}}
.toolbar button {{
    background: #333;
    color: #bbb;
    border: 1px solid #444;
    padding: 4px 12px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 12px;
}}
.toolbar button:hover {{ background: #444; color: #eee; }}
.tooltip {{
    position: absolute;
    background: #1e1e1e;
    border: 1px solid #555;
    border-radius: 6px;
    padding: 10px 14px;
    font-size: 12px;
    color: #ddd;
    pointer-events: none;
    z-index: 100;
    white-space: pre-line;
    box-shadow: 0 4px 16px rgba(0,0,0,0.5);
    display: none;
}}
</style>
</head>
<body>
"##,
        graph_name = graph_name
    );
}

fn write_summary_bar(
    html: &mut String,
    graph_name: &str,
    node_count: usize,
    failed_count: usize,
    slow_count: usize,
    total_ms: f64,
) {
    let total_str = format_duration(total_ms);
    let fail_class = if failed_count > 0 { "fail" } else { "ok" };
    let slow_class = if slow_count > 0 { "slow" } else { "ok" };

    let _ = write!(
        html,
        r##"<div class="summary-bar">
  <h1>Graph Node Profiler<span class="graph-name">{graph_name}</span></h1>
  <div class="stat"><span class="label">Total</span><span class="value">{total_str}</span></div>
  <div class="stat"><span class="label">Nodes</span><span class="value">{node_count}</span></div>
  <div class="stat"><span class="label">Failed</span><span class="value {fail_class}">{failed_count}</span></div>
  <div class="stat"><span class="label">Slow</span><span class="value {slow_class}">{slow_count}</span></div>
</div>
"##,
    );
}

fn write_graph_section(
    html: &mut String,
    profile_map: &HashMap<&str, &NodeProfile>,
    _edges: &[EdgeInfo],
    positions: &[NodePosition],
    routes: &[EdgeRoute],
    slow_threshold_ms: f64,
    svg_width: f64,
    svg_height: f64,
) {
    let _ = write!(
        html,
        r##"<div class="graph-section">
<div class="toolbar">
  <button onclick="zoomIn()">+ Zoom In</button>
  <button onclick="zoomOut()">- Zoom Out</button>
  <button onclick="resetZoom()">Reset</button>
</div>
<div class="graph-container" id="graphContainer">
<svg id="graphSvg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" xmlns="http://www.w3.org/2000/svg">
<defs>
  <pattern id="grid" width="20" height="20" patternUnits="userSpaceOnUse">
    <circle cx="10" cy="10" r="0.6" fill="#3a3a3a" opacity="0.5"/>
  </pattern>
  <filter id="nodeShadow" x="-10%" y="-10%" width="130%" height="140%">
    <feDropShadow dx="0" dy="3" stdDeviation="6" flood-color="#000" flood-opacity="0.45"/>
  </filter>
  <marker id="arrowGray" markerWidth="8" markerHeight="6" refX="8" refY="3" orient="auto">
    <path d="M0,0 L8,3 L0,6" fill="none" stroke="#666" stroke-width="1.2"/>
  </marker>
</defs>
<rect width="100%" height="100%" fill="#222"/>
<rect width="100%" height="100%" fill="url(#grid)"/>
"##,
        w = svg_width,
        h = svg_height
    );

    // Draw edges
    let _ = write!(html, "<g class=\"edges\">\n");
    for route in routes {
        write_edge_svg(html, route);
    }
    let _ = write!(html, "</g>\n");

    // Draw nodes
    let _ = write!(html, "<g class=\"nodes\">\n");
    for pos in positions {
        let profile = profile_map.get(pos.name.as_str()).copied();
        write_node_svg(html, pos, profile, slow_threshold_ms);
    }
    let _ = write!(html, "</g>\n");

    let _ = write!(
        html,
        r##"</svg>
</div>
<div class="tooltip" id="tooltip"></div>
</div>
"##
    );
}

fn write_edge_svg(html: &mut String, route: &EdgeRoute) {
    let sx = route.source_x;
    let sy = route.source_y;
    let tx = route.target_x;
    let ty = route.target_y;

    let dx = (tx - sx).abs();
    let offset = (dx * 0.45).max(40.0);

    let stroke_color = if route.conditional {
        "#7a7a5a"
    } else {
        "#666"
    };
    let dash_attr = if route.conditional {
        " stroke-dasharray=\"6,4\""
    } else {
        ""
    };

    let cx1 = sx + offset;
    let cy1 = sy;
    let cx2 = tx - offset;
    let cy2 = ty;

    html.push_str(&format!(
        "<path d=\"M{sx:.1},{sy:.1} C{cx1:.1},{cy1:.1} {cx2:.1},{cy2:.1} {tx:.1},{ty:.1}\" \
         fill=\"none\" stroke=\"{stroke_color}\" stroke-width=\"2\" \
         stroke-linecap=\"round\"{dash_attr} marker-end=\"url(#arrowGray)\"/>\n"
    ));

    // Edge label
    if let Some(label) = &route.label {
        let mx = (sx + tx) / 2.0;
        let my = (sy + ty) / 2.0 - 8.0;
        html.push_str(&format!(
            "<text x=\"{mx:.1}\" y=\"{my:.1}\" text-anchor=\"middle\" \
             fill=\"#999\" font-size=\"10\" font-family=\"monospace\">{label}</text>\n"
        ));
    }
}

fn write_node_svg(
    html: &mut String,
    pos: &NodePosition,
    profile: Option<&NodeProfile>,
    _slow_threshold_ms: f64,
) {
    if pos.is_special {
        write_special_node_svg(html, pos);
        return;
    }

    let x = pos.x;
    let y = pos.y;
    let w = pos.width;
    let h = pos.height;

    // Determine colors based on status
    let (header_bg, header_text, border_color, status_icon) = match profile {
        Some(p) if !p.success => ("#6a2c2c", "#f0b0b0", "#8a3a3a", "\u{2717}"),
        Some(p) if p.is_slow => ("#5c4a1e", "#f0d090", "#8a7a3a", "\u{26A0}"),
        Some(_) => ("#2c5a2c", "#b0e0b0", "#3a7a3a", "\u{2713}"),
        None => ("#3a3a3a", "#aaaaaa", "#505050", "?"),
    };

    // Node body
    html.push_str(&format!(
        "<g class=\"node\" data-name=\"{name}\" filter=\"url(#nodeShadow)\">\n\
         <rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"8\" ry=\"8\" fill=\"#2d2d2d\" stroke=\"{border}\" stroke-width=\"1.5\"/>\n\
         <rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"36\" rx=\"8\" ry=\"8\" fill=\"{hbg}\"/>\n\
         <rect x=\"{x:.1}\" y=\"{yh:.1}\" width=\"{w:.1}\" height=\"10\" fill=\"{hbg}\"/>\n",
        name = pos.name,
        border = border_color,
        hbg = header_bg,
        yh = y + 28.0,
    ));

    // Header text
    let display_name = if pos.name.len() > 28 {
        format!("{}...", &pos.name[..25])
    } else {
        pos.name.clone()
    };
    html.push_str(&format!(
        "<text x=\"{tx:.1}\" y=\"{ty:.1}\" fill=\"{ht}\" font-size=\"13\" font-weight=\"bold\" \
         font-family=\"'Segoe UI', sans-serif\">{name}</text>\n\
         <text x=\"{ix:.1}\" y=\"{ty:.1}\" fill=\"{ht}\" font-size=\"14\" text-anchor=\"end\">{icon}</text>\n",
        tx = x + 14.0,
        ty = y + 23.0,
        ht = header_text,
        name = html_escape(&display_name),
        ix = x + w - 12.0,
        icon = status_icon,
    ));

    // Separator line
    html.push_str(&format!(
        "<line x1=\"{x1:.1}\" y1=\"{yl:.1}\" x2=\"{x2:.1}\" y2=\"{yl:.1}\" stroke=\"#404040\" stroke-width=\"0.5\"/>\n",
        x1 = x + 8.0,
        x2 = x + w - 8.0,
        yl = y + 37.0,
    ));

    // Content
    if let Some(p) = profile {
        let start_str = format_timestamp(p.start_time);
        let end_str = format_timestamp(p.end_time);
        let dur_str = format_duration(p.duration_ms);
        let lx = x + 14.0;
        let vx = x + 80.0;

        html.push_str(&format!(
            "<text x=\"{lx:.1}\" y=\"{r1:.1}\" fill=\"#888\" font-size=\"10\" font-family=\"monospace\">START</text>\n\
             <text x=\"{vx:.1}\" y=\"{r1:.1}\" fill=\"#bbb\" font-size=\"11\" font-family=\"monospace\">{start}</text>\n\
             <text x=\"{lx:.1}\" y=\"{r2:.1}\" fill=\"#888\" font-size=\"10\" font-family=\"monospace\">END</text>\n\
             <text x=\"{vx:.1}\" y=\"{r2:.1}\" fill=\"#bbb\" font-size=\"11\" font-family=\"monospace\">{end}</text>\n\
             <line x1=\"{sx:.1}\" y1=\"{dl:.1}\" x2=\"{ex:.1}\" y2=\"{dl:.1}\" stroke=\"#404040\" stroke-width=\"0.5\"/>\n\
             <text x=\"{lx:.1}\" y=\"{r3:.1}\" fill=\"#aaa\" font-size=\"10\" font-family=\"monospace\">DURATION</text>\n\
             <text x=\"{vx:.1}\" y=\"{r3:.1}\" fill=\"#e0e0e0\" font-size=\"12\" font-weight=\"bold\" font-family=\"monospace\">{dur}</text>\n",
            r1 = y + 58.0,
            r2 = y + 78.0,
            dl = y + 88.0,
            sx = x + 10.0,
            ex = x + w - 10.0,
            r3 = y + 106.0,
            start = start_str,
            end = end_str,
            dur = dur_str,
        ));

        // Slow badge
        if p.is_slow {
            html.push_str(&format!(
                "<rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"60\" height=\"20\" rx=\"4\" fill=\"#5c4a1e\"/>\n\
                 <text x=\"{btx:.1}\" y=\"{bty:.1}\" fill=\"#e8a94d\" font-size=\"10\" font-weight=\"bold\" \
                 font-family=\"sans-serif\">\u{26A0} SLOW</text>\n",
                bx = x + 14.0,
                by = y + 116.0,
                btx = x + 20.0,
                bty = y + 130.0,
            ));
        }

        // Error badge
        if !p.success {
            let err_msg = p.error_message.as_deref().unwrap_or("Unknown error");
            let truncated = if err_msg.len() > 35 {
                format!("{}...", &err_msg[..32])
            } else {
                err_msg.to_string()
            };
            let badge_y = if p.is_slow { y + 140.0 } else { y + 116.0 };
            html.push_str(&format!(
                "<rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{bw:.1}\" height=\"20\" rx=\"4\" fill=\"#4a1e1e\"/>\n\
                 <text x=\"{btx:.1}\" y=\"{bty:.1}\" fill=\"#e85d5d\" font-size=\"10\" \
                 font-family=\"monospace\">\u{2717} {msg}</text>\n",
                bx = x + 14.0,
                by = badge_y,
                bw = w - 28.0,
                btx = x + 20.0,
                bty = badge_y + 14.0,
                msg = html_escape(&truncated),
            ));
        }
    } else {
        html.push_str(&format!(
            "<text x=\"{cx:.1}\" y=\"{cy:.1}\" text-anchor=\"middle\" fill=\"#666\" \
             font-size=\"12\" font-style=\"italic\">No profiling data</text>\n",
            cx = x + w / 2.0,
            cy = y + 90.0,
        ));
    }

    // Input pin (left side)
    html.push_str(&format!(
        "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"6\" fill=\"#3a7ab5\" stroke=\"#222\" stroke-width=\"2\"/>\n",
        px = x,
        py = y + h / 2.0,
    ));

    // Output pin (right side)
    html.push_str(&format!(
        "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"6\" fill=\"#3a7ab5\" stroke=\"#222\" stroke-width=\"2\"/>\n",
        px = x + w,
        py = y + h / 2.0,
    ));

    html.push_str("</g>\n");
}

fn write_special_node_svg(html: &mut String, pos: &NodePosition) {
    let x = pos.x;
    let y = pos.y;
    let w = pos.width;
    let h = pos.height;

    let is_start = {
        let lower = pos.name.to_lowercase();
        lower == "__start__" || lower == "start"
    };

    let (bg, border, text_color, label) = if is_start {
        ("#2c5a2c", "#4a8a4a", "#b0e0b0", "START")
    } else {
        ("#5a2c2c", "#8a4a4a", "#e0b0b0", "END")
    };

    let pin_x = if is_start { x + w } else { x };

    html.push_str(&format!(
        "<g class=\"node special\" data-name=\"{name}\" filter=\"url(#nodeShadow)\">\n\
         <rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"{r:.1}\" ry=\"{r:.1}\" \
         fill=\"{bg}\" stroke=\"{border}\" stroke-width=\"1.5\"/>\n\
         <text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"middle\" fill=\"{tc}\" font-size=\"13\" \
         font-weight=\"bold\" font-family=\"sans-serif\">{label}</text>\n\
         <circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"5\" fill=\"#3a7ab5\" stroke=\"#222\" stroke-width=\"2\"/>\n\
         </g>\n",
        name = pos.name,
        r = h / 2.0,
        tx = x + w / 2.0,
        ty = y + h / 2.0 + 4.5,
        tc = text_color,
        px = pin_x,
        py = y + h / 2.0,
    ));
}

fn write_detail_table(html: &mut String, profiles: &[NodeProfile]) {
    let _ = write!(
        html,
        r##"<div class="table-section">
<h2>Node Details</h2>
<table>
<thead><tr>
  <th>#</th><th>Node</th><th>Start Time</th><th>End Time</th><th>Duration</th><th>Status</th><th>Flags</th><th>Error</th>
</tr></thead>
<tbody>
"##
    );

    // Sort by start_time for display
    let mut sorted: Vec<&NodeProfile> = profiles.iter().collect();
    sorted.sort_by(|a, b| {
        a.start_time
            .partial_cmp(&b.start_time)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for (i, p) in sorted.iter().enumerate() {
        let status_class = if p.success { "status-ok" } else { "status-fail" };
        let status_text = if p.success { "OK" } else { "FAIL" };

        let mut flags = String::new();
        if p.is_slow {
            flags.push_str("<span class=\"badge-slow\">SLOW</span>");
        }
        if !p.success {
            flags.push_str("<span class=\"badge-fail\">FAIL</span>");
        }
        if flags.is_empty() {
            flags.push('-');
        }

        let error_display = match &p.error_message {
            Some(msg) => {
                let truncated = if msg.len() > 60 {
                    format!("{}...", &msg[..57])
                } else {
                    msg.clone()
                };
                format!(
                    "<span class=\"error-cell\" title=\"{full}\">{short}</span>",
                    full = html_escape(msg),
                    short = html_escape(&truncated)
                )
            }
            None => "-".to_string(),
        };

        html.push_str(&format!(
            "<tr>\n  <td>{idx}</td><td>{name}</td>\
             <td style=\"font-family:monospace\">{start}</td>\
             <td style=\"font-family:monospace\">{end}</td>\
             <td style=\"font-family:monospace;font-weight:600\">{dur}</td>\
             <td class=\"{sc}\">{st}</td><td>{flags}</td><td>{err}</td>\n</tr>\n",
            idx = i + 1,
            name = html_escape(&p.name),
            start = format_timestamp(p.start_time),
            end = format_timestamp(p.end_time),
            dur = format_duration(p.duration_ms),
            sc = status_class,
            st = status_text,
            err = error_display,
        ));
    }

    let _ = write!(html, "</tbody>\n</table>\n</div>\n");
}

fn write_footer_scripts(html: &mut String) {
    let _ = write!(
        html,
        r##"<script>
(function() {{
  const container = document.getElementById('graphContainer');
  const svg = document.getElementById('graphSvg');
  const tooltip = document.getElementById('tooltip');
  let scale = 1;
  let isPanning = false;
  let startX, startY, scrollLeft, scrollTop;

  window.zoomIn = function() {{
    scale = Math.min(scale * 1.2, 3);
    svg.style.transform = `scale(${{scale}})`;
    svg.style.transformOrigin = '0 0';
  }};
  window.zoomOut = function() {{
    scale = Math.max(scale / 1.2, 0.3);
    svg.style.transform = `scale(${{scale}})`;
    svg.style.transformOrigin = '0 0';
  }};
  window.resetZoom = function() {{
    scale = 1;
    svg.style.transform = 'scale(1)';
  }};

  container.addEventListener('mousedown', function(e) {{
    isPanning = true;
    startX = e.pageX - container.offsetLeft;
    startY = e.pageY - container.offsetTop;
    scrollLeft = container.scrollLeft;
    scrollTop = container.scrollTop;
  }});
  container.addEventListener('mouseleave', function() {{ isPanning = false; }});
  container.addEventListener('mouseup', function() {{ isPanning = false; }});
  container.addEventListener('mousemove', function(e) {{
    if (!isPanning) return;
    e.preventDefault();
    const dx = (e.pageX - container.offsetLeft) - startX;
    const dy = (e.pageY - container.offsetTop) - startY;
    container.scrollLeft = scrollLeft - dx;
    container.scrollTop = scrollTop - dy;
  }});

  container.addEventListener('wheel', function(e) {{
    e.preventDefault();
    if (e.deltaY < 0) {{ window.zoomIn(); }}
    else {{ window.zoomOut(); }}
  }}, {{ passive: false }});

  document.querySelectorAll('.node').forEach(function(node) {{
    node.style.cursor = 'pointer';
    node.addEventListener('mouseenter', function(e) {{
      const name = node.getAttribute('data-name');
      tooltip.textContent = name;
      tooltip.style.display = 'block';
    }});
    node.addEventListener('mousemove', function(e) {{
      tooltip.style.left = (e.pageX + 14) + 'px';
      tooltip.style.top = (e.pageY + 14) + 'px';
    }});
    node.addEventListener('mouseleave', function() {{
      tooltip.style.display = 'none';
    }});
  }});
}})();
</script>
"##
    );
}

fn format_duration(ms: f64) -> String {
    if ms < 1.0 {
        format!("{:.2}\u{00B5}s", ms * 1000.0)
    } else if ms < 1000.0 {
        format!("{:.1}ms", ms)
    } else {
        format!("{:.2}s", ms / 1000.0)
    }
}

fn format_timestamp(unix_secs: f64) -> String {
    let secs = unix_secs as i64;
    let millis = ((unix_secs - secs as f64) * 1000.0) as u32;

    if let Some(dt) = chrono::DateTime::from_timestamp(secs, millis * 1_000_000) {
        let local = dt.with_timezone(&chrono::Local);
        local.format("%H:%M:%S%.3f").to_string()
    } else {
        format!("{:.3}", unix_secs)
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
