
//! ARA 1655 Enzyme Kinetics Lab — stdlib only.
pub const PORT: u16 = 16550;
pub const DEMO_JSON: &str = r##"{"vmax": 100, "km": 2.5, "substrate": 5}"##;
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1655 — Enzyme Kinetics Lab</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#38bdf833,transparent),radial-gradient(800px 500px at 110% 110%,#38bdf822,transparent),#07090f;color:#f4f6fb}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e8ecf5;font-weight:700;cursor:pointer}.pill button.on{background:#38bdf8;color:#10131c}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 6px;line-height:1.05}.sub{color:#c3cad9;max-width:760px;line-height:1.55;font-size:18px}
.grid{display:grid;gap:18px;margin-top:18px}.layout-side{grid-template-columns:minmax(280px,5fr) 7fr}.layout-side2{grid-template-columns:7fr minmax(280px,5fr)}.layout-top,.layout-top2{grid-template-columns:1fr 1fr}.layout-top .heroCard,.layout-top2 .formCard{grid-column:1/-1}
@media(max-width:760px){.grid{grid-template-columns:1fr!important}}
.card{background:rgba(255,255,255,.065);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);min-width:0}
.hero{min-height:230px;display:flex;align-items:flex-end;gap:12px;flex-wrap:wrap;align-content:flex-end}.bar{flex:1;min-width:26px;border-radius:14px 14px 4px 4px;background:linear-gradient(180deg,#38bdf8,#38bdf855);box-shadow:0 0 24px #38bdf844}
.tri{width:86px;height:78px;background:linear-gradient(180deg,#38bdf8,#38bdf866);clip-path:polygon(50% 0,100% 100%,0 100%);display:flex;align-items:flex-end;justify-content:center;color:#10131c;font-weight:900;font-size:26px}.tri span{padding-bottom:8px}
.cube{width:52px;height:52px;border:2px solid #38bdf8;border-radius:10px;background:#38bdf822;transform:rotate(8deg)}
.rung{height:30px;border-radius:999px;background:linear-gradient(90deg,#38bdf8,#38bdf844);color:#10131c;font-weight:800;display:flex;align-items:center;padding:0 14px;flex-basis:auto}
.gauge{width:128px;height:128px;border-radius:50%;background:conic-gradient(#38bdf8 calc(var(--v)*1%),rgba(255,255,255,.12) 0);display:grid;place-items:center}.gauge b{background:#0b0e16;width:88px;height:88px;border-radius:50%;display:grid;place-items:center;font-size:24px}
.heroSvg{width:100%;height:220px}.heroSvg path{stroke:#38bdf8}.heroSvg line{stroke:rgba(255,255,255,.35)}
.ped{width:100%;display:grid;gap:26px}.ped div{display:flex;gap:34px;justify-content:center}.ped i{width:44px;height:44px;border:3px solid #38bdf8;background:#38bdf833}.ped .ci{border-radius:50%}.ped .sq{border-radius:8px}
.plate{width:220px;height:220px;border-radius:50%;margin:auto;background:conic-gradient(#38bdf8 0 42%,#38bdf8 42% 72%,#f472b6 72% 100%);display:grid;place-items:center;border:12px solid rgba(255,255,255,.18)}.plate span{background:#0b0e16;width:92px;height:92px;border-radius:50%;display:grid;place-items:center;font-size:40px}
label{display:block;margin:12px 0;color:#c3cad9;font-weight:650}input{width:100%;margin-top:6px;padding:12px 14px;border-radius:14px;border:1px solid rgba(255,255,255,.2);background:#0b0e16;color:#fff;font-size:16px}
.btn{border:0;border-radius:999px;padding:13px 24px;font-weight:900;background:#38bdf8;color:#10131c;cursor:pointer;margin-top:10px}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}.metric{background:rgba(255,255,255,.06);border:1px solid #38bdf855;border-radius:20px;padding:16px;overflow-wrap:anywhere}.metric b{display:block;font-size:30px;color:#38bdf8}.metric span{color:#c3cad9;font-size:13px}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#0b0e16;border-radius:16px;padding:14px;color:#dbe4f5;max-height:340px;overflow:auto}
.note{color:#aeb8cb;line-height:1.55;font-size:14px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1655 · 127.0.0.1:16550</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<main class="grid layout-top">
<section class="card heroCard"><h2 data-i18n="hero"></h2><div class="hero" id="hero"></div><p class="note" data-i18n="local"></p></section>
<section class="card formCard"><h2 data-i18n="run"></h2><label><span data-i18n="f_vmax"></span><input id="in_vmax" type="number" step="any" value="100"></label><label><span data-i18n="f_km"></span><input id="in_km" type="number" step="any" value="2.5"></label><label><span data-i18n="f_substrate"></span><input id="in_substrate" type="number" step="any" value="5"></label><button class="btn" id="run" data-i18n="run"></button><p class="note" id="msg"></p></section>
<section class="card"><h2 data-i18n="result"></h2><div class="metrics" id="metrics"></div><pre id="out"></pre></section>
</main><p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Enzyme Kinetics Lab", "subtitle": "See Michaelis–Menten saturation happen.", "hero": "saturation curve plot", "run": "Run analysis", "result": "Result", "local": "Local & private — runs only on 127.0.0.1, no external network.", "limits": "Ideal Michaelis–Menten model: no inhibition, cooperativity or diffusion limits. Teaching intuition, not assay analysis.", "ok": "Updated locally.", "err": "Check the values and try again.", "demo": "Demo data", "f_vmax": "Vmax (µmol/min)", "f_km": "Km (mM)", "f_substrate": "Substrate [S] (mM)"}, "pt": {"title": "Laboratório de Cinética Enzimática", "subtitle": "Veja a saturação de Michaelis–Menten acontecer.", "hero": "saturation curve plot", "run": "Executar análise", "result": "Resultado", "local": "Local e privado — roda só em 127.0.0.1, sem rede externa.", "limits": "Modelo ideal de Michaelis–Menten: sem inibição, cooperatividade ou limites de difusão. Intuição para ensino, não análise de ensaio.", "ok": "Atualizado localmente.", "err": "Confira os valores e tente de novo.", "demo": "Dados da demo", "f_vmax": "Vmax (µmol/min)", "f_km": "Km (mM)", "f_substrate": "Substrato [S] (mM)"}, "es": {"title": "Laboratorio de Cinética Enzimática", "subtitle": "Mira cómo ocurre la saturación de Michaelis–Menten.", "hero": "saturation curve plot", "run": "Ejecutar análisis", "result": "Resultado", "local": "Local y privado — funciona solo en 127.0.0.1, sin red externa.", "limits": "Modelo ideal de Michaelis–Menten: sin inhibición, cooperatividad ni límites de difusión. Intuición para enseñanza, no análisis de ensayo.", "ok": "Actualizado localmente.", "err": "Revisa los valores e inténtalo de nuevo.", "demo": "Datos de demostración", "f_vmax": "Vmax (µmol/min)", "f_km": "Km (mM)", "f_substrate": "Sustrato [S] (mM)"}};
let lang=localStorage.getItem("ara1655-lang")||"en"; if(!I18N[lang])lang="en";
const KEYS=["vmax","km","substrate"]; let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));}
function render(){if(!data)return; const flat=[];
 (function walk(o,p){for(const k in o){const v=o[k]; if(typeof v==="number")flat.push([p+k,v]); else if(v&&typeof v==="object"&&!Array.isArray(v))walk(v,p+k+".");}})(data,"");
 document.getElementById("metrics").innerHTML=flat.slice(0,8).map(x=>'<div class="metric"><b>'+(Math.round(x[1]*1000)/1000)+'</b><span>'+x[0]+'</span></div>').join("");
 document.getElementById("out").textContent=JSON.stringify(data,null,2);}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1655-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const body={};KEYS.forEach(k=>body[k]=parseFloat(document.getElementById("in_"+k).value));
 const r=await fetch("/api/kinetics",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
(function(){const h=document.getElementById("hero"); h.innerHTML='<svg viewBox="0 0 320 180" class=heroSvg><path d="M10 170 C90 170 120 40 310 25" fill=none stroke-width=5/><line x1=10 y1=170 x2=310 y2=170/><line x1=10 y1=170 x2=10 y2=10/></svg>'})();
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;render();});
apply();
</script></body></html>
"##;
pub const CHART: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="760" height="360" viewBox="0 0 760 360"><rect width="760" height="360" fill="#0b0e16"/><text x="36" y="42" fill="#f4f6fb" font-family="sans-serif" font-size="24" font-weight="bold">ARA 1655 — Enzyme Kinetics Lab</text><rect x="60" y="216" width="64" height="84" rx="10" fill="#38bdf8"/><text x="92" y="208" text-anchor="middle" fill="#e8ecf5" font-size="15">33</text><text x="92" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">0.5Km</text><rect x="165" y="172" width="64" height="128" rx="10" fill="#38bdf8"/><text x="197" y="164" text-anchor="middle" fill="#e8ecf5" font-size="15">50</text><text x="197" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">Km</text><rect x="270" y="129" width="64" height="171" rx="10" fill="#38bdf8"/><text x="302" y="121" text-anchor="middle" fill="#e8ecf5" font-size="15">67</text><text x="302" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">2Km</text><rect x="375" y="96" width="64" height="204" rx="10" fill="#38bdf8"/><text x="407" y="88" text-anchor="middle" fill="#e8ecf5" font-size="15">80</text><text x="407" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">4Km</text><rect x="480" y="73" width="64" height="227" rx="10" fill="#38bdf8"/><text x="512" y="65" text-anchor="middle" fill="#e8ecf5" font-size="15">89</text><text x="512" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">8Km</text><rect x="585" y="60" width="64" height="240" rx="10" fill="#38bdf8"/><text x="617" y="52" text-anchor="middle" fill="#e8ecf5" font-size="15">94</text><text x="617" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">16Km</text></svg>
"##;
pub fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}

pub fn compute(input: &str) -> Result<String, String> {
    let vmax = field_num(input, "vmax").unwrap_or(100.0);
    let km = field_num(input, "km").unwrap_or(2.5);
    let s = field_num(input, "substrate").unwrap_or(5.0);
    if vmax <= 0.0 || km <= 0.0 || s < 0.0 { return Err("vmax/km must be positive, substrate >= 0".into()); }
    let v = vmax * s / (km + s);
    let sat = 100.0 * s / (km + s);
    let curve: Vec<String> = [0.25,0.5,1.0,2.0,4.0,8.0].iter().map(|m| {
        let x = km * m; format!("{{\"substrate\":{:.3},\"velocity\":{:.2}}}", x, vmax*x/(km+x)) }).collect();
    Ok(format!("{{\"vmax\":{},\"km\":{},\"substrate\":{},\"velocity\":{:.3},\"saturation_percent\":{:.2},\"half_max_at_km\":{},\"curve\":[{}]}}",
        vmax, km, s, v, sat, km, curve.join(",")))
}

