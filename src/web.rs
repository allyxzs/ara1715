pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1715 — Cross Training Circuit Builder</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#34d39933,transparent),#07110d;color:#ecfdf5;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0}.sub{color:#9fc7b4;max-width:640px}
.badge{color:#34d399;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#ecfdf5;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#34d399;color:#052e1f}
.card{background:rgba(10,32,24,.72);border:1px solid #34d39955;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45)}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1.1fr 1fr}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px}
.metric b{font-size:clamp(24px,4vw,36px);display:block;color:#34d399}
.metric span,.fld span{color:#9fc7b4;font-size:13px}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 120px}
input{background:#07110d;border:1px solid #1f4d3a;color:#ecfdf5;border-radius:12px;padding:12px;font-size:16px;width:100%}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#34d399;color:#052e1f;border:0;border-radius:999px;padding:13px 26px;font-weight:800;cursor:pointer}
table{width:100%;border-collapse:collapse}td{padding:9px 6px;border-bottom:1px solid rgba(255,255,255,.08);overflow-wrap:anywhere}
td:last-child{text-align:right;font-weight:700}
.chips{display:flex;flex-wrap:wrap;gap:10px}
.chip{background:rgba(52,211,153,.12);border:1px solid #34d39966;border-radius:999px;padding:9px 15px;font-weight:600}
.chip small{color:#9fc7b4;font-weight:500}
.timerbox{text-align:center;background:rgba(255,255,255,.04);border-radius:18px;padding:18px;margin-top:16px}
.timerbox .big{font-size:clamp(44px,8vw,72px);font-weight:800;color:#34d399;line-height:1}
.timerbox .phase{font-size:18px;font-weight:700;margin-top:6px}
footer{color:#9fc7b4;margin-top:22px;font-size:13px}
svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1715</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div>
<div class="metrics" id="metrics" style="margin-top:16px"></div></section>
<section class="card"><h2 data-i18n="calculate"></h2>
<form id="form"><label class="fld"><span data-i18n="in_stations"></span><input id="f_stations" type="number" step="any" value="8"></label><label class="fld"><span data-i18n="in_work"></span><input id="f_work_sec" type="number" step="any" value="40"></label><label class="fld"><span data-i18n="in_rest"></span><input id="f_rest_sec" type="number" step="any" value="20"></label><label class="fld"><span data-i18n="in_rounds"></span><input id="f_rounds" type="number" step="any" value="3"></label><label class="fld"><span data-i18n="in_level"></span><input id="f_level" type="number" step="any" value="2"></label><button class="go" type="submit" data-i18n="calculate"></button></form>
<h3 data-i18n="result"></h3><div id="rows"></div>
<div class="timerbox"><div class="big" id="tclock">--:--</div><div class="phase" id="tphase"></div>
<p><button class="go" id="tbtn" data-i18n="start"></button></p></div>
<p class="sub" data-i18n="note"></p></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="stations"></h2><div class="chips" id="chips"></div></section>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"title": "Cross Training Circuit Builder", "subtitle": "Balanced conditioning circuits with work/rest timers — local and private.", "hero": "Station loop", "calculate": "Build circuit", "result": "Circuit summary", "stations": "Stations in order", "timer": "Station timer", "start": "Start timer", "stop": "Stop", "phase_work": "Work", "phase_rest": "Rest", "phase_round_rest": "Round rest", "phase_done": "Done — nice work!", "round_word": "Round", "note": "Patterns rotate legs → push → pull → core → cardio, so no muscle group repeats back to back. Calories assume 70 kg.", "footer": "ARA 1715 · runs only on 127.0.0.1:17150 · no data leaves this machine", "in_stations": "Stations (4–12)", "in_work": "Work (seconds)", "in_rest": "Rest (seconds)", "in_rounds": "Rounds (1–6)", "in_level": "Level (1–3)", "m_total": "Total time", "m_ratio": "Work : rest", "m_density": "Work density", "m_kcal": "Est. kcal", "r_work_total": "Total work time", "r_round_rest": "Rest between rounds", "r_balance": "Balance score /100", "r_patterns": "Patterns covered", "r_recommendation": "Recommendation", "rec_dense": "Very dense — extend rests if form breaks", "rec_balanced": "Balanced density — hold this structure", "rec_gentle": "Gentle density — add work or rounds to progress", "pat_legs": "Legs", "pat_push": "Push", "pat_pull": "Pull", "pat_core": "Core", "pat_cardio": "Cardio", "ex_chair_squat": "Chair squat", "ex_squat": "Squat", "ex_jump_squat": "Jump squat", "ex_wall_pushup": "Wall push-up", "ex_pushup": "Push-up", "ex_diamond_pushup": "Diamond push-up", "ex_towel_row": "Towel row", "ex_band_row": "Band row", "ex_pullup": "Pull-up", "ex_dead_bug": "Dead bug", "ex_plank": "Plank", "ex_hollow_hold": "Hollow hold", "ex_march": "High march", "ex_jumping_jack": "Jumping jack", "ex_burpee": "Burpee"}, "pt": {"title": "Montador de Circuito Cross Training", "subtitle": "Circuitos de condicionamento equilibrados com temporizadores de trabalho/descanso — local e privado.", "hero": "Loop de estações", "calculate": "Montar circuito", "result": "Resumo do circuito", "stations": "Estações em ordem", "timer": "Temporizador de estações", "start": "Iniciar temporizador", "stop": "Parar", "phase_work": "Trabalho", "phase_rest": "Descanso", "phase_round_rest": "Descanso entre voltas", "phase_done": "Fim — bom trabalho!", "round_word": "Volta", "note": "Os padrões giram pernas → empurrar → puxar → core → cardio, sem repetir grupo muscular em seguida. Calorias assumem 70 kg.", "footer": "ARA 1715 · roda só em 127.0.0.1:17150 · nenhum dado sai desta máquina", "in_stations": "Estações (4–12)", "in_work": "Trabalho (segundos)", "in_rest": "Descanso (segundos)", "in_rounds": "Voltas (1–6)", "in_level": "Nível (1–3)", "m_total": "Tempo total", "m_ratio": "Trabalho : descanso", "m_density": "Densidade de trabalho", "m_kcal": "Kcal estimadas", "r_work_total": "Tempo total de trabalho", "r_round_rest": "Descanso entre voltas", "r_balance": "Índice de equilíbrio /100", "r_patterns": "Padrões cobertos", "r_recommendation": "Recomendação", "rec_dense": "Muito denso — aumente os descansos se a técnica cair", "rec_balanced": "Densidade equilibrada — mantenha esta estrutura", "rec_gentle": "Densidade leve — some trabalho ou voltas para progredir", "pat_legs": "Pernas", "pat_push": "Empurrar", "pat_pull": "Puxar", "pat_core": "Core", "pat_cardio": "Cardio", "ex_chair_squat": "Agachamento na cadeira", "ex_squat": "Agachamento", "ex_jump_squat": "Agachamento com salto", "ex_wall_pushup": "Flexão na parede", "ex_pushup": "Flexão de braço", "ex_diamond_pushup": "Flexão diamante", "ex_towel_row": "Remada com toalha", "ex_band_row": "Remada com faixa", "ex_pullup": "Barra fixa", "ex_dead_bug": "Dead bug", "ex_plank": "Prancha", "ex_hollow_hold": "Hollow hold", "ex_march": "Marcha alta", "ex_jumping_jack": "Polichinelo", "ex_burpee": "Burpee"}, "es": {"title": "Constructor de Circuitos Cross Training", "subtitle": "Circuitos de acondicionamiento equilibrados con temporizadores de trabajo/descanso — local y privado.", "hero": "Bucle de estaciones", "calculate": "Crear circuito", "result": "Resumen del circuito", "stations": "Estaciones en orden", "timer": "Temporizador de estaciones", "start": "Iniciar temporizador", "stop": "Detener", "phase_work": "Trabajo", "phase_rest": "Descanso", "phase_round_rest": "Descanso entre rondas", "phase_done": "Fin — ¡buen trabajo!", "round_word": "Ronda", "note": "Los patrones giran piernas → empuje → tirón → core → cardio, sin repetir grupo muscular seguido. Calorías suponen 70 kg.", "footer": "ARA 1715 · corre solo en 127.0.0.1:17150 · ningún dato sale de esta máquina", "in_stations": "Estaciones (4–12)", "in_work": "Trabajo (segundos)", "in_rest": "Descanso (segundos)", "in_rounds": "Rondas (1–6)", "in_level": "Nivel (1–3)", "m_total": "Tiempo total", "m_ratio": "Trabajo : descanso", "m_density": "Densidad de trabajo", "m_kcal": "Kcal estimadas", "r_work_total": "Tiempo total de trabajo", "r_round_rest": "Descanso entre rondas", "r_balance": "Índice de equilibrio /100", "r_patterns": "Patrones cubiertos", "r_recommendation": "Recomendación", "rec_dense": "Muy denso — alarga los descansos si cae la técnica", "rec_balanced": "Densidad equilibrada — mantén esta estructura", "rec_gentle": "Densidad suave — suma trabajo o rondas para progresar", "pat_legs": "Piernas", "pat_push": "Empuje", "pat_pull": "Tirón", "pat_core": "Core", "pat_cardio": "Cardio", "ex_chair_squat": "Sentadilla en silla", "ex_squat": "Sentadilla", "ex_jump_squat": "Sentadilla con salto", "ex_wall_pushup": "Flexión en pared", "ex_pushup": "Flexión de brazos", "ex_diamond_pushup": "Flexión diamante", "ex_towel_row": "Remo con toalla", "ex_band_row": "Remo con banda", "ex_pullup": "Dominada", "ex_dead_bug": "Dead bug", "ex_plank": "Plancha", "ex_hollow_hold": "Hollow hold", "ex_march": "Marcha alta", "ex_jumping_jack": "Jumping jack", "ex_burpee": "Burpee"}};
const FIELDS = ["stations", "work_sec", "rest_sec", "rounds", "level"];
let lang = localStorage.getItem("ara1715-lang") || "en";
let last = null, timer = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1715-lang", lang); applyLang();
});
function render(d){
  last = d;
  document.getElementById("metrics").innerHTML = d.metrics.map(m =>
    `<div class="metric"><b>${m.v}</b><span>${t("m_"+m.k)}</span></div>`).join("");
  document.getElementById("rows").innerHTML = "<table>" + d.rows.map(r =>
    `<tr><td>${t("r_"+r.k)}</td><td>${String(r.v).startsWith("@")?t(String(r.v).slice(1)):r.v}</td></tr>`).join("") + "</table>";
  document.getElementById("chips").innerHTML = d.stations.map((s,i) =>
    `<span class="chip">${i+1}. ${t("ex_"+s.k)} <small>· ${t("pat_"+s.p)} · ${s.work}s</small></span>`).join("");
  const cx=350, cy=200, R=140, n=d.stations.length;
  const pts = d.stations.map((s,i)=>{ const a=-Math.PI/2+i*2*Math.PI/n; return [cx+R*Math.cos(a), cy+R*Math.sin(a)]; });
  document.getElementById("hero").innerHTML =
    `<svg viewBox="0 0 700 400"><circle cx="${cx}" cy="${cy}" r="${R}" fill="none" stroke="#34d399" stroke-width="3" stroke-dasharray="7 9" opacity=".55"/>` +
    pts.map((p,i)=>`<circle cx="${p[0]}" cy="${p[1]}" r="34" fill="rgba(52,211,153,${0.25+0.09*i})" stroke="#34d399" stroke-width="2"/>`+
      `<text x="${p[0]}" y="${p[1]-2}" fill="#ecfdf5" font-size="17" font-weight="800" text-anchor="middle">${i+1}</text>`+
      `<text x="${p[0]}" y="${p[1]+17}" fill="#9fc7b4" font-size="12" text-anchor="middle">${t("pat_"+d.stations[i].p)}</text>`).join("") +
    `<text x="${cx}" y="${cy-4}" fill="#34d399" font-size="40" font-weight="800" text-anchor="middle">${d.metrics[0].v}</text>`+
    `<text x="${cx}" y="${cy+26}" fill="#9fc7b4" font-size="15" text-anchor="middle">${d.rounds} × ${n}</text></svg>`;
}
function clock(s){ return Math.floor(s/60)+":"+String(s%60).padStart(2,"0"); }
document.getElementById("tbtn").onclick = () => {
  if (timer){ clearInterval(timer); timer=null; document.getElementById("tbtn").textContent=t("start"); return; }
  if (!last) return;
  const phases = [];
  for (let r=1;r<=last.rounds;r++){
    last.stations.forEach((s,i)=>{
      phases.push({sec:s.work, label:t("phase_work")+" · "+t("ex_"+s.k), round:r});
      if (i<last.stations.length-1) phases.push({sec:s.rest, label:t("phase_rest"), round:r});
    });
    if (r<last.rounds) phases.push({sec:60, label:t("phase_round_rest"), round:r});
  }
  let idx=0, left=phases[0].sec;
  const show=()=>{ document.getElementById("tclock").textContent=clock(left);
    document.getElementById("tphase").textContent=t("round_word")+" "+phases[idx].round+"/"+last.rounds+" · "+phases[idx].label; };
  document.getElementById("tbtn").textContent=t("stop"); show();
  timer=setInterval(()=>{ left--; if (left<0){ idx++; if (idx>=phases.length){ clearInterval(timer); timer=null;
      document.getElementById("tclock").textContent="0:00"; document.getElementById("tphase").textContent=t("phase_done");
      document.getElementById("tbtn").textContent=t("start"); return; } left=phases[idx].sec; } show(); },1000);
};
async function load(){ const r = await fetch("/api/demo"); render(await r.json()); }
document.getElementById("form").onsubmit = async e => {
  e.preventDefault();
  const body = {}; FIELDS.forEach(f => body[f] = parseFloat(document.getElementById("f_"+f).value));
  const r = await fetch("/api/build", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  render(await r.json());
};
applyLang(); load();
</script></body></html>
"####;

use crate::nucleo::{build, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub fn health_json() -> String { "{\"ok\":true,\"agente\":\"ara1715\",\"porta\":17150}".to_string() }

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/build") => (200, "application/json", report_json(&build(parse_input(body)))),
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17150")?;
    println!("ARA 1715 Cross Training Circuit Builder at http://127.0.0.1:17150");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}
