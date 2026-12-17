//! Trilingual page for ARA 1111 (EN default, PT, ES): turquoise walking trail.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1111 — Daily Movement Guide</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#134e4a,transparent),radial-gradient(820px 520px at 112% 112%,#042f2e,transparent),#021a17;color:#ecfdf5}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(153,246,228,.25);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ccfbf1;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#2dd4bf,#0d9488);color:#04201d}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#a7f3ea;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(153,246,228,.22);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.trail{width:100%;height:auto;display:block}
.nums{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px;margin-top:16px}
.num{border-radius:22px;padding:18px;background:rgba(45,212,191,.10);border:1px solid rgba(45,212,191,.35)}
.num small{color:#5eead4;font-weight:700;text-transform:uppercase;letter-spacing:.06em}
.num b{font-size:44px;display:block;margin-top:6px}
.weeks{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:14px}
.week{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(153,246,228,.2)}
.week b{font-size:34px}.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.14);margin-top:10px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#5eead4,#0d9488)}
.days{display:flex;flex-wrap:wrap;gap:10px}.day{border-radius:999px;padding:10px 18px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.15);color:#99f6e4;font-weight:700}
.day.walk{background:linear-gradient(90deg,#2dd4bf,#0d9488);color:#04201d;border-color:transparent}
.steps{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:14px}
.step{border-radius:22px;padding:18px;background:rgba(255,255,255,.06)}
.step b{font-size:32px;display:block}
form{display:flex;flex-wrap:wrap;gap:14px;align-items:end}label{display:flex;flex-direction:column;gap:6px;font-weight:700;color:#99f6e4}
select,input{border-radius:14px;border:1px solid rgba(153,246,228,.35);background:#03211d;color:#ecfdf5;padding:12px 14px;font-size:16px}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:linear-gradient(90deg,#2dd4bf,#0d9488);color:#04201d;cursor:pointer}
.note{color:#8fd8cd;font-size:14px;line-height:1.6;margin-top:16px}ul{line-height:1.7}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1111</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="trail"></h2><p class="note" data-i18n="trailhint"></p>
<svg class="trail" viewBox="0 0 880 300" role="img" aria-label="walking trail">
<path d="M60 240 C 220 120, 320 270, 460 170 S 700 70, 820 110" fill="none" stroke="#14b8a6" stroke-width="5" opacity=".55" stroke-linecap="round"/>
<path d="M60 240 C 220 120, 320 270, 460 170 S 700 70, 820 110" fill="none" stroke="#2dd4bf" stroke-width="15" stroke-dasharray="2 28" stroke-linecap="round"/>
<g id="pins"></g></svg>
<div class="nums" id="nums"></div></section>
<section class="card"><h2 data-i18n="session"></h2><div class="steps" id="steps"></div>
<h3 data-i18n="schedule"></h3><div class="days" id="days"></div></section>
<section class="card"><h2 data-i18n="weeks"></h2><div class="weeks" id="weeks"></div>
<h3 data-i18n="tips"></h3><ul id="tips"></ul></section>
<section class="card"><h2 data-i18n="build"></h2><p class="note" data-i18n="buildhint"></p>
<form id="form">
<label><span data-i18n="level"></span><select id="level">
<option value="starting" data-i18n="starting"></option>
<option value="light" data-i18n="light"></option>
<option value="regular" data-i18n="regular"></option></select></label>
<label><span data-i18n="minutes"></span><input id="minutes" type="number" min="5" max="120" value="20"></label>
<label><span data-i18n="days"></span><input id="daysin" type="number" min="1" max="7" value="5"></label>
<button class="btn" type="submit" data-i18n="makeplan"></button></form>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Daily Movement Guide",subtitle:"A gentle walking trail in plain language: tell it your current level, the minutes you have and your days, and get a gradual 4-week routine with distance markers — private and offline.",trail:"Your trail and its distance markers",trailhint:"Markers split one walk into easy checkpoints. Distance is a rough estimate at an easy pace.",perday:"Minutes per walk",daysweek:"Days a week",weekly:"Minutes in week 4",estdist:"Est. km per walk",min:"min",session:"One walk, step by step",warmup:"Warm up, easy",mainwalk:"Main walk, comfortable",cooldown:"Cool down, easy",schedule:"Walking days (rest on the others)",weeks:"Four gentle weeks",week:"Week",tips:"Simple general tips",build:"Build your routine",buildhint:"General information only, in plain language. Choose honestly and start slow.",level:"Current level",starting:"Just starting",light:"Lightly active",regular:"Already regular",minutes:"Minutes available per day",days:"Days per week",makeplan:"Make my plan",limits:"Honest limits: general information in plain language, not medical advice. This guide does not replace a health professional, gives no diagnosis and no individual prescription. If you feel pain, dizziness or shortness of breath, stop and seek professional guidance.",mon:"Mon",tue:"Tue",wed:"Wed",thu:"Thu",fri:"Fri",sat:"Sat",sun:"Sun",cue_start_slow:"Start slow",cue_halfway:"Halfway — breathe easy",cue_water:"Sip some water",cue_finish_easy:"Finish easy, well done",tip_start_slow:"Start slower than you think you need to; the first minutes are for warming up.",tip_warm_up:"Warm up with a few easy minutes and finish the same way.",tip_hydrate:"Carry water and take small sips along the way.",tip_rest:"Rest days are part of the plan, not a failure.",tip_shoes:"Comfortable shoes and a safe, familiar route help a lot.",tip_stop_if_pain:"Stop if something hurts and talk to a health professional.",ok:"Plan updated.",err:"Please check the values (minutes 5–120, days 1–7)."},
pt:{title:"Guia de Movimento Diário",subtitle:"Uma trilha de caminhada suave em linguagem simples: diga seu nível atual, os minutos que você tem e seus dias, e receba um roteiro gradual de 4 semanas com marcos de distância — privado e offline.",trail:"Sua trilha e os marcos de distância",trailhint:"Os marcos dividem uma caminhada em pontos fáceis de conferir. A distância é uma estimativa aproximada em ritmo leve.",perday:"Minutos por caminhada",daysweek:"Dias por semana",weekly:"Minutos na semana 4",estdist:"Km estimados por caminhada",min:"min",session:"Uma caminhada, passo a passo",warmup:"Aquecer, leve",mainwalk:"Caminhada principal, confortável",cooldown:"Desacelerar, leve",schedule:"Dias de caminhada (descanse nos outros)",weeks:"Quatro semanas suaves",week:"Semana",tips:"Dicas gerais simples",build:"Monte seu roteiro",buildhint:"Informação geral apenas, em linguagem simples. Escolha com honestidade e comece devagar.",level:"Nível atual",starting:"Começando agora",light:"Um pouco ativo",regular:"Já caminho com regularidade",minutes:"Minutos disponíveis por dia",days:"Dias por semana",makeplan:"Montar meu plano",limits:"Limites honestos: informação geral em linguagem simples, não é orientação médica. Este guia não substitui um profissional de saúde, não faz diagnóstico nem prescrição individual. Se sentir dor, tontura ou falta de ar, pare e procure orientação profissional.",mon:"Seg",tue:"Ter",wed:"Qua",thu:"Qui",fri:"Sex",sat:"Sáb",sun:"Dom",cue_start_slow:"Comece devagar",cue_halfway:"Metade do caminho — respire tranquilo",cue_water:"Tome um gole de água",cue_finish_easy:"Termine leve, parabéns",tip_start_slow:"Comece mais devagar do que você acha que precisa; os primeiros minutos são para aquecer.",tip_warm_up:"Aqueça com alguns minutos leves e termine do mesmo jeito.",tip_hydrate:"Leve água e tome goles pequenos pelo caminho.",tip_rest:"Dias de descanso fazem parte do plano, não são fracasso.",tip_shoes:"Calçado confortável e um trajeto seguro e conhecido ajudam muito.",tip_stop_if_pain:"Pare se algo doer e fale com um profissional de saúde.",ok:"Plano atualizado.",err:"Confira os valores (minutos 5–120, dias 1–7)."},
es:{title:"Guía de Movimiento Diario",subtitle:"Un sendero de caminata suave en lenguaje simple: indica tu nivel actual, los minutos que tienes y tus días, y recibe una rutina gradual de 4 semanas con marcas de distancia — privada y sin conexión.",trail:"Tu sendero y sus marcas de distancia",trailhint:"Las marcas dividen una caminata en puntos fáciles de comprobar. La distancia es una estimación aproximada a ritmo suave.",perday:"Minutos por caminata",daysweek:"Días por semana",weekly:"Minutos en la semana 4",estdist:"Km estimados por caminata",min:"min",session:"Una caminata, paso a paso",warmup:"Calentar, suave",mainwalk:"Caminata principal, cómoda",cooldown:"Bajar el ritmo, suave",schedule:"Días de caminata (descansa los demás)",weeks:"Cuatro semanas suaves",week:"Semana",tips:"Consejos generales simples",build:"Arma tu rutina",buildhint:"Solo información general, en lenguaje simple. Elige con honestidad y empieza despacio.",level:"Nivel actual",starting:"Empezando ahora",light:"Un poco activo",regular:"Ya camino con regularidad",minutes:"Minutos disponibles por día",days:"Días por semana",makeplan:"Armar mi plan",limits:"Límites honestos: información general en lenguaje simple, no es consejo médico. Esta guía no sustituye a un profesional de salud, no hace diagnóstico ni prescripción individual. Si sientes dolor, mareo o falta de aire, detente y busca orientación profesional.",mon:"Lun",tue:"Mar",wed:"Mié",thu:"Jue",fri:"Vie",sat:"Sáb",sun:"Dom",cue_start_slow:"Empieza despacio",cue_halfway:"Mitad del camino — respira tranquilo",cue_water:"Toma un sorbo de agua",cue_finish_easy:"Termina suave, bien hecho",tip_start_slow:"Empieza más despacio de lo que crees necesario; los primeros minutos son para calentar.",tip_warm_up:"Calienta con unos minutos suaves y termina igual.",tip_hydrate:"Lleva agua y toma sorbos pequeños en el camino.",tip_rest:"Los días de descanso son parte del plan, no un fracaso.",tip_shoes:"Calzado cómodo y una ruta segura y conocida ayudan mucho.",tip_stop_if_pain:"Detente si algo duele y habla con un profesional de salud.",ok:"Plan actualizado.",err:"Revisa los valores (minutos 5–120, días 1–7)."}};
let lang=localStorage.getItem("ara1111-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
const ANCH=[[60,240],[320,262],[560,140],[820,110]];
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],d=data,w4=d.weeks[3];
 document.getElementById("pins").innerHTML=d.markers.map((m,i)=>
  '<circle cx="'+ANCH[i][0]+'" cy="'+ANCH[i][1]+'" r="24" fill="#0d9488" stroke="#99f6e4" stroke-width="3"/>'+
  '<text x="'+ANCH[i][0]+'" y="'+(ANCH[i][1]+5)+'" text-anchor="middle" font-size="15" font-weight="700" fill="#04201d">'+m.at_percent+'%</text>'+
  '<text x="'+ANCH[i][0]+'" y="'+(ANCH[i][1]+52)+'" text-anchor="middle" font-size="15" fill="#99f6e4">'+m.at_minute+' '+t.min+' · '+m.at_km.toFixed(2)+' km</text>'+
  '<text x="'+ANCH[i][0]+'" y="'+(ANCH[i][1]+74)+'" text-anchor="middle" font-size="14" fill="#5eead4">'+t[m.cue]+'</text>').join("");
 document.getElementById("nums").innerHTML=
  [[t.perday,d.target_minutes+" "+t.min],[t.daysweek,d.days_per_week],[t.weekly,w4.weekly_minutes+" "+t.min],[t.estdist,w4.est_km_per_session.toFixed(2)+" km"]]
  .map(x=>'<div class="num"><small>'+x[0]+'</small><b>'+x[1]+'</b></div>').join("");
 document.getElementById("steps").innerHTML=
  [[t.warmup,d.warmup_minutes],[t.mainwalk,d.main_minutes],[t.cooldown,d.cooldown_minutes]]
  .map(x=>'<div class="step"><span>'+x[0]+'</span><b>'+x[1]+" "+t.min+'</b></div>').join("");
 document.getElementById("days").innerHTML=["mon","tue","wed","thu","fri","sat","sun"]
  .map(k=>'<span class="day'+(d.schedule.includes(k)?" walk":"")+'">'+t[k]+'</span>').join("");
 document.getElementById("weeks").innerHTML=d.weeks.map(w=>
  '<div class="week"><span>'+t.week+" "+w.week+'</span><b>'+w.minutes_per_session+" "+t.min+'</b>'+
  '<div class="bar"><i style="width:'+(w.minutes_per_session/45*100)+'%"></i></div>'+
  '<p class="note">'+w.weekly_minutes+" "+t.min+" · "+w.est_km_week.toFixed(2)+" km</p></div>").join("");
 document.getElementById("tips").innerHTML=d.tips.map(k=>"<li>"+t[k]+"</li>").join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1111-lang",lang);apply();});
document.getElementById("form").onsubmit=async e=>{e.preventDefault();
 const body=JSON.stringify({level:document.getElementById("level").value,
  minutes_available:+document.getElementById("minutes").value,
  days_per_week:+document.getElementById("daysin").value});
 try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body});
  if(!r.ok)throw 0; data=await r.json(); render();
  document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(_){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"##;
