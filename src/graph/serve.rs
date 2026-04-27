use crate::graph::export::{export, GRAPH_JSON_PATH};
use crate::storage::Storage;
use anyhow::{Context, Result};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub fn serve(storage: &impl Storage, port: u16) -> Result<()> {
    let graph = export(storage)?;
    let listener = TcpListener::bind(("127.0.0.1", port))
        .with_context(|| format!("Failed to bind 127.0.0.1:{port}"))?;
    let addr = listener.local_addr()?;
    println!("Control room: http://{}", addr);
    println!(
        "Graph artifact: {}",
        storage.workspace_root().join(GRAPH_JSON_PATH).display()
    );

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let root = storage.workspace_root().to_path_buf();
                if let Err(err) = handle_connection(&mut stream, &root, &graph.schema_version) {
                    let _ = write_response(
                        &mut stream,
                        "500 Internal Server Error",
                        "text/plain; charset=utf-8",
                        &format!("control room error: {err}"),
                    );
                }
            }
            Err(err) => eprintln!("control room connection failed: {err}"),
        }
    }

    Ok(())
}

fn handle_connection(stream: &mut TcpStream, root: &std::path::Path, schema: &str) -> Result<()> {
    let mut buffer = [0; 2048];
    let n = stream.read(&mut buffer)?;
    let request = String::from_utf8_lossy(&buffer[..n]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    match path {
        "/" | "/index.html" => write_response(
            stream,
            "200 OK",
            "text/html; charset=utf-8",
            &viewer_html(schema),
        ),
        "/system-graph.json" => {
            let graph_path = root.join(GRAPH_JSON_PATH);
            let json = fs::read_to_string(&graph_path)
                .with_context(|| format!("Failed to read {}", graph_path.display()))?;
            write_response(stream, "200 OK", "application/json", &json)
        }
        _ => write_response(
            stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            "not found",
        ),
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &str,
) -> Result<()> {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

fn viewer_html(schema: &str) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Motherlabs Ecosystem Control Room</title>
<style>
:root {{
  color-scheme: dark;
  --bg: #080b0f;
  --panel: #101820;
  --panel2: #141f29;
  --text: #e8eef3;
  --muted: #99a9b7;
  --line: #273746;
  --green: #2ce38a;
  --yellow: #ffd45a;
  --red: #ff5f57;
  --blue: #62a8ff;
}}
* {{ box-sizing: border-box; }}
body {{
  margin: 0;
  font-family: ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  background: var(--bg);
  color: var(--text);
  height: 100vh;
  overflow: hidden;
}}
.shell {{
  display: grid;
  grid-template-columns: 280px 1fr 340px;
  grid-template-rows: 58px 1fr;
  height: 100vh;
}}
header {{
  grid-column: 1 / 4;
  display: flex;
  align-items: center;
  gap: 18px;
  padding: 0 18px;
  border-bottom: 1px solid var(--line);
  background: #0b1117;
}}
h1 {{ margin: 0; font-size: 18px; font-weight: 700; }}
.pill {{
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 5px 9px;
  border: 1px solid var(--line);
  background: var(--panel);
  font-size: 12px;
  color: var(--muted);
}}
.dot {{ width: 10px; height: 10px; border-radius: 50%; display: inline-block; }}
.green {{ background: var(--green); box-shadow: 0 0 14px var(--green); }}
.yellow {{ background: var(--yellow); box-shadow: 0 0 14px var(--yellow); }}
.red {{ background: var(--red); box-shadow: 0 0 14px var(--red); }}
.blue {{ background: var(--blue); box-shadow: 0 0 14px var(--blue); }}
aside, main {{
  min-height: 0;
  overflow: auto;
}}
aside {{
  background: var(--panel);
  border-right: 1px solid var(--line);
  padding: 14px;
}}
.right {{
  border-left: 1px solid var(--line);
  border-right: 0;
}}
main {{
  background: #0a0e13;
  position: relative;
}}
.section-title {{
  margin: 0 0 9px;
  color: var(--muted);
  font-size: 12px;
  text-transform: uppercase;
  letter-spacing: .08em;
}}
.gauge {{
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 9px 0;
  border-bottom: 1px solid var(--line);
  font-size: 13px;
}}
.gauge strong {{ font-size: 16px; }}
#graph {{
  width: 100%;
  height: 100%;
  display: block;
}}
.node circle {{
  stroke-width: 2;
  stroke: #ffffff88;
}}
.node text {{
  fill: var(--text);
  font-size: 11px;
  pointer-events: none;
}}
.node:hover circle {{ stroke: #fff; stroke-width: 3; }}
.edge {{ stroke: #526476; stroke-width: 1.2; opacity: .55; }}
.card {{
  border: 1px solid var(--line);
  background: var(--panel2);
  padding: 11px;
  margin-bottom: 10px;
}}
.card h2 {{ margin: 0 0 8px; font-size: 16px; }}
.meta {{ color: var(--muted); font-size: 12px; line-height: 1.4; }}
ul {{ padding-left: 18px; margin: 8px 0 0; }}
li {{ margin: 5px 0; }}
button {{
  appearance: none;
  border: 1px solid var(--line);
  background: #182633;
  color: var(--text);
  padding: 7px 9px;
  font: inherit;
}}
.filters {{
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
  padding: 10px;
  border-bottom: 1px solid var(--line);
  background: #0d141b;
}}
.filters button.active {{
  border-color: #e8eef3;
  background: #223447;
}}
</style>
</head>
<body>
<div class="shell">
  <header>
    <h1>Motherlabs Ecosystem Control Room</h1>
    <span class="pill"><span id="overallDot" class="dot blue"></span><span id="overall">loading</span></span>
    <span class="pill" id="counts">schema {schema}</span>
    <span class="pill" id="generated">waiting for graph</span>
  </header>
  <aside>
    <p class="section-title">Pressure</p>
    <div id="gauges"></div>
    <p class="section-title" style="margin-top:18px">Build Surfaces</p>
    <div id="recommendations"></div>
  </aside>
  <main>
    <div class="filters">
      <button data-filter="all" class="active">All</button>
      <button data-filter="red">Red</button>
      <button data-filter="yellow">Yellow</button>
      <button data-filter="missing-evidence">Missing Evidence</button>
      <button data-filter="approval-gated">Approval Gated</button>
      <button data-filter="build-surface">Build Surface</button>
    </div>
    <svg id="graph" role="img" aria-label="MotherForge system graph"></svg>
  </main>
  <aside class="right">
    <p class="section-title">Selected Node</p>
    <div id="details" class="card"><h2>Control room</h2><p class="meta">Select a node to inspect evidence, risks, gates, and recommendation.</p></div>
  </aside>
</div>
<script>
const color = {{ green: '#2ce38a', yellow: '#ffd45a', red: '#ff5f57', blue: '#62a8ff' }};
const order = ['semantic_authority','spec','pack','action','procedure','permission','proof','validator','evidence','memory','runtime','compiler','control_plane','future_workbench','external','build_surface','worker'];
let graphData = null;
let activeFilter = 'all';
fetch('/system-graph.json').then(r => r.json()).then(draw);
function dot(state) {{ return `<span class="dot ${{state}}"></span>`; }}
function draw(data) {{
  graphData = data;
  document.getElementById('overall').textContent = data.overall_health;
  document.getElementById('overallDot').className = 'dot ' + data.overall_health;
  document.getElementById('counts').textContent = `${{data.pack_count}} packs / ${{data.nodes.length}} nodes / ${{data.edges.length}} edges`;
  document.getElementById('generated').textContent = data.generated_at;
  document.getElementById('gauges').innerHTML = data.gauges.map(g => `<div class="gauge"><span>${{dot(g.state)}} ${{g.name}}</span><strong>${{g.value}}</strong></div>`).join('');
  document.getElementById('recommendations').innerHTML = data.recommendations.slice(0, 8).map(r => `<div class="card"><strong>P${{r.priority}} ${{r.title}}</strong><p class="meta">${{r.owner_agent}} / ${{r.reason}}</p></div>`).join('') || '<p class="meta">No recommendations.</p>';

  const svg = document.getElementById('graph');
  const w = svg.clientWidth || 900;
  const h = svg.clientHeight || 700;
  svg.setAttribute('viewBox', `0 0 ${{w}} ${{h}}`);
  svg.innerHTML = '';
  const byId = new Map(data.nodes.map(n => [n.id, n]));
  const visibleNodes = data.nodes.filter(matchesFilter);
  const visibleIds = new Set(visibleNodes.map(n => n.id));
  const grouped = new Map();
  for (const n of visibleNodes) {{
    const layer = n.layer || 'other';
    if (!grouped.has(layer)) grouped.set(layer, []);
    grouped.get(layer).push(n);
  }}
  const layers = Array.from(grouped.keys()).sort((a,b) => order.indexOf(a) - order.indexOf(b));
  const pos = new Map();
  const xGap = w / Math.max(layers.length + 1, 2);
  layers.forEach((layer, i) => {{
    const list = grouped.get(layer);
    const yGap = h / Math.max(list.length + 1, 2);
    list.forEach((n, j) => pos.set(n.id, {{ x: xGap * (i + 1), y: yGap * (j + 1) }}));
  }});
  for (const e of data.edges) {{
    if (!visibleIds.has(e.source) || !visibleIds.has(e.target)) continue;
    const a = pos.get(e.source), b = pos.get(e.target);
    if (!a || !b) continue;
    const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
    line.setAttribute('class', 'edge');
    line.setAttribute('x1', a.x); line.setAttribute('y1', a.y);
    line.setAttribute('x2', b.x); line.setAttribute('y2', b.y);
    svg.appendChild(line);
  }}
  for (const n of visibleNodes) {{
    const p = pos.get(n.id);
    const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    g.setAttribute('class', 'node');
    g.setAttribute('transform', `translate(${{p.x}},${{p.y}})`);
    g.addEventListener('click', () => selectNode(n));
    const c = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
    c.setAttribute('r', n.health === 'red' ? 12 : n.health === 'yellow' ? 10 : 8);
    c.setAttribute('fill', color[n.health] || color.blue);
    c.setAttribute('filter', 'drop-shadow(0 0 7px currentColor)');
    const t = document.createElementNS('http://www.w3.org/2000/svg', 'text');
    t.setAttribute('x', 14);
    t.setAttribute('y', 4);
    t.textContent = n.label.length > 28 ? n.label.slice(0, 26) + '...' : n.label;
    g.appendChild(c); g.appendChild(t); svg.appendChild(g);
  }}
  selectNode(visibleNodes.find(n => n.health === 'red') || visibleNodes[0] || data.nodes[0]);
}}
document.querySelectorAll('.filters button').forEach(button => {{
  button.addEventListener('click', () => {{
    activeFilter = button.dataset.filter;
    document.querySelectorAll('.filters button').forEach(b => b.classList.remove('active'));
    button.classList.add('active');
    draw(graphData);
  }});
}});
function matchesFilter(n) {{
  if (activeFilter === 'all') return true;
  if (activeFilter === 'red' || activeFilter === 'yellow') return n.health === activeFilter;
  if (activeFilter === 'missing-evidence') return (n.risks || []).some(r => r.toLowerCase().includes('missing evidence')) || !(n.evidence || []).length;
  if (activeFilter === 'approval-gated') return (n.gates || []).some(g => g.includes('approval_required=true')) || (n.risks || []).some(r => r.toLowerCase().includes('approval'));
  if (activeFilter === 'build-surface') return n.layer === 'build_surface' || !!n.recommendation || n.health === 'red' || n.health === 'yellow';
  return true;
}}
function list(items) {{
  return items && items.length ? '<ul>' + items.map(i => `<li>${{i}}</li>`).join('') + '</ul>' : '<p class="meta">None recorded.</p>';
}}
function selectNode(n) {{
  document.getElementById('details').innerHTML = `
    <h2>${{dot(n.health)}} ${{n.label}}</h2>
    <p class="meta">${{n.node_type}} / ${{n.layer}}</p>
    <p class="meta">${{n.health_reason || ''}}</p>
    <p>${{n.summary || ''}}</p>
    <p class="section-title">Evidence</p>${{list(n.evidence)}}
    <p class="section-title">Risks</p>${{list(n.risks)}}
    <p class="section-title">Gates</p>${{list(n.gates)}}
    <p class="section-title">Recommendation</p><p class="meta">${{n.recommendation || 'No immediate build surface.'}}</p>`;
}}
</script>
</body>
</html>"#
    )
}
