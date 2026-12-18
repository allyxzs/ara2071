pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2071 — Brain Computer Interface Explainer</title>
<style>
*{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:#0a0c12;color:#eef1f6;min-height:100vh}
body::before{content:'';position:fixed;inset:0;background:radial-gradient(720px 420px at 18% -5%,#f8717133,transparent 65%),radial-gradient(640px 420px at 95% 110%,#f8717122,transparent 65%);pointer-events:none}
.wrap{position:relative;max-width:1120px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}
.badge{background:#f87171;color:#10131c;font-weight:800;border-radius:999px;padding:7px 14px;font-size:14px}
h1{font-size:clamp(24px,4.4vw,40px);margin:0;letter-spacing:-.5px}
.sub{color:#aab3c5;margin:4px 0 0;max-width:640px}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#c8d0df;border-radius:999px;padding:7px 15px;font-weight:700;cursor:pointer}
.langs button.on{background:#f87171;color:#10131c}
.grid{display:grid;grid-template-columns:1.25fr 1fr;gap:18px;margin-top:22px}
@media(max-width:820px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.045);border:1px solid rgba(255,255,255,.11);border-radius:24px;padding:22px;backdrop-filter:blur(10px);box-shadow:0 18px 44px rgba(0,0,0,.35)}
.hero-svg{width:100%;height:auto;display:block}
h2{margin:0 0 8px;font-size:21px} p{color:#aab3c5;line-height:1.55}
form{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:13px;margin-top:14px}
label{display:flex;flex-direction:column;gap:6px;font-size:13px;color:#c8d0df;font-weight:600}
label.check{flex-direction:row;align-items:center;padding-top:22px}
input,select{background:#12151f;border:1px solid rgba(255,255,255,.16);color:#fff;border-radius:13px;padding:11px 12px;font-size:15px;width:100%}
input[type=checkbox]{width:20px;height:20px;accent-color:#f87171}
.actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:17px}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;cursor:pointer;font-size:15px;background:#f87171;color:#10131c}
.btn.ghost{background:transparent;color:#f87171;border:1.5px solid #f87171}
.score{font-size:74px;font-weight:900;line-height:1;color:#f87171;letter-spacing:-2px}
.headline{font-size:19px;font-weight:750;margin:8px 0}
ul{margin:10px 0;padding-left:20px;color:#cfd7e6;line-height:1.65}
.note{border-left:4px solid #f87171;padding:10px 14px;background:rgba(255,255,255,.04);border-radius:0 14px 14px 0;color:#c8d0df;font-size:14px;line-height:1.55}
footer{color:#7d8698;font-size:13px;margin-top:22px;text-align:center}
</style></head><body><div class="wrap">
<header><div class="brand"><span class="badge">ARA 2071</span><div><h1>Brain Computer Interface Explainer</h1><p class="sub" data-i18n="subtitle"></p></div></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card"><svg viewBox="0 0 640 220" class="hero-svg" role="img" aria-label="neural signal waves"><polyline points="0,90.0 16,97.3 32,104.9 48,112.1 64,118.1 80,122.4 96,124.3 112,123.5 128,119.9 144,113.5 160,104.8 176,94.3 192,83.0 208,71.7 224,61.4 240,53.0 256,47.2 272,44.8 288,45.9 304,50.4 320,58.1 336,68.4 352,80.2 368,92.8 384,105.0 400,115.8 416,124.4 432,130.1 448,132.4 464,131.5 480,127.3 496,120.5 512,111.8 528,101.8 544,91.6 560,82.1 576,73.8 592,67.5 608,63.6 624,62.0 640,62.8" fill="none" stroke="#f87171" stroke-opacity="1" stroke-width="3.0" stroke-linecap="round"/><polyline points="0,126.7 16,129.5 32,131.0 48,130.8 64,128.8 80,125.0 96,119.6 112,112.9 128,105.5 144,97.9 160,90.8 176,84.8 192,80.6 208,78.5 224,78.9 240,81.8 256,87.0 272,94.2 288,102.7 304,112.0 320,121.1 336,129.5 352,136.3 368,141.0 384,143.2 400,142.8 416,139.9 432,134.8 448,127.9 464,119.9 480,111.5 496,103.4 512,96.2 528,90.6 544,86.8 560,85.0 576,85.4 592,87.6 608,91.3 624,96.2 640,101.6" fill="none" stroke="#f87171" stroke-opacity="0.65" stroke-width="2.6" stroke-linecap="round"/><polyline points="0,138.7 16,136.7 32,133.6 48,129.8 64,125.4 80,120.7 96,116.2 112,112.4 128,109.5 144,108.0 160,108.0 176,109.6 192,112.8 208,117.4 224,123.0 240,129.3 256,135.6 272,141.4 288,146.4 304,149.9 320,151.8 336,151.8 352,149.9 368,146.4 384,141.4 400,135.5 416,129.2 432,123.0 448,117.3 464,112.7 480,109.5 496,107.8 512,107.8 528,109.4 544,112.3 560,116.2 576,120.7 592,125.4 608,129.8 624,133.7 640,136.8" fill="none" stroke="#f87171" stroke-opacity="0.4" stroke-width="2.2" stroke-linecap="round"/><polyline points="0,140.7 16,138.3 32,136.0 48,133.8 64,132.2 80,131.2 96,131.1 112,131.9 128,133.5 144,136.0 160,139.1 176,142.7 192,146.4 208,149.9 224,152.9 240,155.2 256,156.4 272,156.6 288,155.6 304,153.6 320,150.6 336,146.9 352,142.8 368,138.8 384,135.0 400,131.8 416,129.5 432,128.2 448,128.0 464,129.0 480,130.8 496,133.5 512,136.6 528,140.0 544,143.3 560,146.3 576,148.7 592,150.4 608,151.3 624,151.4 640,150.7" fill="none" stroke="#f87171" stroke-opacity="0.25" stroke-width="1.7999999999999998" stroke-linecap="round"/><circle cx="80" cy="70" r="5" fill="#f87171"><animate attributeName="opacity" values="1;.2;1" dur="1.6s" repeatCount="indefinite"/></circle><circle cx="200" cy="108" r="5" fill="#f87171"><animate attributeName="opacity" values="1;.2;1" dur="1.9000000000000001s" repeatCount="indefinite"/></circle><circle cx="320" cy="146" r="5" fill="#f87171"><animate attributeName="opacity" values="1;.2;1" dur="2.2s" repeatCount="indefinite"/></circle><circle cx="440" cy="70" r="5" fill="#f87171"><animate attributeName="opacity" values="1;.2;1" dur="2.5s" repeatCount="indefinite"/></circle><circle cx="560" cy="108" r="5" fill="#f87171"><animate attributeName="opacity" values="1;.2;1" dur="2.8s" repeatCount="indefinite"/></circle></svg><h2 data-i18n="heroTitle"></h2><p data-i18n="heroText"></p></section>
<section class="card"><h2 data-i18n="run"></h2><form id="form"><label><span data-i18n="f_modality"></span><select id="modality"><option value="eeg">eeg</option><option value="ecog" selected>ecog</option><option value="intracortical">intracortical</option><option value="fnirs">fnirs</option></select></label><label><span data-i18n="f_channels"></span><input id="channels" type="number" step="any" value="64"></label><label><span data-i18n="f_sampling"></span><input id="sampling" type="number" step="any" value="1000"></label><label><span data-i18n="f_latency"></span><input id="latency" type="number" step="any" value="40"></label></form>
<div class="actions"><button class="btn" id="go" data-i18n="run"></button><button class="btn ghost" id="demo" data-i18n="demo"></button></div>
<div id="out" aria-live="polite"></div></section>
</div>
<p class="note" data-i18n="health" style="margin-top:18px"></p>
<footer data-i18n="footer"></footer></div>
<script>
const I18N={"en":{"subtitle":"BCI signals, uses and limits — explained honestly, on your machine only.","heroTitle":"Neural signal waves","heroText":"Every brain-computer interface trades signal quality against invasiveness, bandwidth and latency. Pick a modality and see the real numbers behind the headlines.","run":"Explain this setup","demo":"Show demo","limits":"Honest limits","health":"Health note: this is an educational explainer, not a medical device and not medical advice. It does not read your brain, diagnose anything, or replace clinicians, researchers or regulators.","footer":"ARA 2071 · local only · 127.0.0.1:20710 · EN/PT/ES","f_modality":"Modality (eeg/ecog/intracortical/fnirs)","f_channels":"Channels","f_sampling":"Sampling rate (Hz)","f_latency":"Latency (ms)"},"pt":{"subtitle":"Sinais, usos e limites de BCI — explicados com honestidade, só na sua máquina.","heroTitle":"Ondas de sinal neural","heroText":"Toda interface cérebro-computador troca qualidade de sinal por invasividade, largura de banda e latência. Escolha uma modalidade e veja os números reais por trás das manchetes.","run":"Explicar esta configuração","demo":"Ver demonstração","limits":"Limites honestos","health":"Nota de saúde: isto é um explicador educacional, não é um dispositivo médico nem orientação médica. Não lê seu cérebro, não diagnostica nada e não substitui clínicos, pesquisadores ou reguladores.","footer":"ARA 2071 · só local · 127.0.0.1:20710 · EN/PT/ES","f_modality":"Modalidade (eeg/ecog/intracortical/fnirs)","f_channels":"Canais","f_sampling":"Taxa de amostragem (Hz)","f_latency":"Latência (ms)"},"es":{"subtitle":"Señales, usos y límites de BCI — explicados con honestidad, solo en su máquina.","heroTitle":"Ondas de señal neural","heroText":"Toda interfaz cerebro-computadora intercambia calidad de señal por invasividad, ancho de banda y latencia. Elija una modalidad y vea los números reales detrás de los titulares.","run":"Explicar esta configuración","demo":"Ver demostración","limits":"Límites honestos","health":"Nota de salud: esto es un explicador educativo, no es un dispositivo médico ni consejo médico. No lee su cerebro, no diagnostica nada y no reemplaza a clínicos, investigadores ni reguladores.","footer":"ARA 2071 · solo local · 127.0.0.1:20710 · EN/PT/ES","f_modality":"Modalidad (eeg/ecog/intracortical/fnirs)","f_channels":"Canales","f_sampling":"Frecuencia de muestreo (Hz)","f_latency":"Latencia (ms)"}};
let lang=localStorage.getItem('ara2071-lang')||'en';
if(!I18N[lang])lang='en';
function apply(){document.documentElement.lang=lang==='pt'?'pt-BR':lang;
document.querySelectorAll('[data-i18n]').forEach(el=>{el.textContent=I18N[lang][el.dataset.i18n]||el.dataset.i18n;});
document.querySelectorAll('.langs button').forEach(b=>b.classList.toggle('on',b.dataset.lang===lang));}
document.querySelectorAll('.langs button').forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem('ara2071-lang',lang);apply();});
function payload(){const p={lang:lang};p.modality=document.getElementById('modality').value;p.channels=+document.getElementById('channels').value;p.sampling_hz=+document.getElementById('sampling').value;p.latency_ms=+document.getElementById('latency').value; return p;}
function render(r){const t=I18N[lang];
document.getElementById('out').innerHTML='<div class="score">'+r.score+'</div><div class="headline">'+r.headline+'</div><ul>'+r.lines.map(x=>'<li>'+x+'</li>').join('')+'</ul><h2>'+t.limits+'</h2><ul>'+r.limits.map(x=>'<li>'+x+'</li>').join('')+'</ul>';}
async function post(){const r=await fetch('/api/explain',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(payload())});render(await r.json());}
async function demo(){const r=await fetch('/api/demo?lang='+lang);render(await r.json());}
document.getElementById('go').onclick=post;
document.getElementById('demo').onclick=demo;
apply();demo();
</script></body></html>
"##;
