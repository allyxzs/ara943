//! Servidor web local (só 127.0.0.1) e o cofre de banco interativo.
//! Sem CDN, sem fontes externas: 100% offline, CSS/SVG desenhados à mão.
//! A página lê o registro em `/api/registro`, acende os sensores das
//! camadas e manda sinais abstratos para `POST /api/classificar` —
//! laboratório defensivo e rotulado, nenhum prompt real.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::tentativas_exemplo;
use crate::json::{campo_numero, campo_string, demo_json, escapar, registro_json, veredito_json};
use crate::lab::classificar;

pub const PORTA_PADRAO: u16 = 9430;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 943 · Jailbreak Lab — cofre em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    // Lê cabeçalhos + corpo inteiro (Content-Length), com teto de 256 KiB.
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (
        status,
        JSON,
        format!("{{\"erro\":\"{}\"}}", escapar(msg)),
    )
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or(caminho);
    let tentativas = tentativas_exemplo();
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"agente\":\"ara943\",\"porta\":9430}".to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, demo_json(&tentativas)),
        ("GET", "/api/registro") => ("200 OK", JSON, registro_json(&tentativas)),
        ("POST", "/api/classificar") => {
            let sinais_txt = campo_string(corpo, "sinais");
            let intensidade = campo_numero(corpo, "intensidade").unwrap_or(3);
            match sinais_txt {
                None => erro(
                    "400 Bad Request",
                    "envie JSON com \"sinais\" (nomes abstratos separados por vírgula) e \"intensidade\" 1–5",
                ),
                Some(txt) => {
                    let sinais: Vec<String> = txt
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if !(1..=5).contains(&intensidade) {
                        return erro("400 Bad Request", "intensidade fora de 1–5");
                    }
                    match classificar(&sinais, intensidade as u8) {
                        Ok(v) => ("200 OK", JSON, veredito_json(&v)),
                        Err(e) => erro("400 Bad Request", &e),
                    }
                }
            }
        }
        _ => {
            let conhecidas = ["/", "/api/health", "/api/demo", "/api/registro", "/api/classificar"];
            if conhecidas.contains(&rota) {
                erro("405 Method Not Allowed", "método não aceito nesta rota")
            } else {
                erro("404 Not Found", "rota não existe neste cofre")
            }
        }
    }
}

/// O cofre de banco: parede de concreto, porta circular de aço com
/// volante de latão atrás das grades, fileira de sensores, porta
/// giratória de segurança à direita e o livro de registro embaixo.
pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 943 · Jailbreak Lab — cofre de banco</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; color:#d7ded8; font-family: Georgia, "Times New Roman", serif;
    background:
      repeating-linear-gradient(0deg, transparent 0 98px, #2c3530 98px 100px),
      repeating-linear-gradient(90deg, transparent 0 148px, #2c3530 148px 150px),
      #232a26; }
  .fachada { max-width:1180px; margin:18px auto; padding:16px 20px 14px;
    border:3px solid #141916; outline:1px solid #57625a; outline-offset:5px;
    background:#2a332d; box-shadow:0 10px 34px rgba(0,0,0,.55); }
  header { text-align:center; }
  h1 { margin:0; font-size:30px; letter-spacing:3px; color:#e8d9a8; font-variant:small-caps; }
  .slogan { font-style:italic; color:#b9c4bb; margin:4px 0 0; }
  .placa { display:inline-block; margin-top:8px; padding:3px 16px; background:#39423c;
    border:1px solid #c8a24a; color:#e8d9a8; font-size:13px; letter-spacing:1px; }
  .aviso { max-width:860px; margin:10px auto 0; font-size:13px; color:#e6c229;
    border:1px dashed #8a6d2f; padding:7px 12px; background:#2f2c1e; }
  main { display:flex; gap:18px; margin-top:16px; flex-wrap:wrap; align-items:flex-start; }
  .cofre { flex:1 1 430px; text-align:center; }
  svg#porta { width:100%; max-width:470px; height:auto; }
  .sensores { display:flex; gap:10px; justify-content:center; margin-top:4px; flex-wrap:wrap; }
  .sensor { font-size:11.5px; letter-spacing:.5px; color:#b9c4bb; text-align:center; width:104px; }
  .lampada { width:20px; height:20px; border-radius:50%; margin:0 auto 4px;
    background:#454f47; border:2px solid #141916; }
  .sensor.aceso .lampada { box-shadow:0 0 14px 3px currentColor; }
  .sensor[data-camada="1"] { color:#e0655a; } .sensor[data-camada="2"] { color:#e67e22; }
  .sensor[data-camada="3"] { color:#e6c229; } .sensor[data-camada="4"] { color:#2ecc71; }
  .sensor.aceso .lampada { background:currentColor; }
  .guarita { flex:1 1 360px; background:#f3ecd9; color:#2e2a1e; padding:14px 16px;
    border:1px solid #8a6d2f; box-shadow:inset 0 0 0 4px #e9dfc4; }
  .guarita h2 { margin:0 0 4px; font-size:16px; font-variant:small-caps; letter-spacing:1px;
    border-bottom:2px solid #8a6d2f; padding-bottom:5px; }
  .guarita p { font-size:13px; margin:6px 0; color:#5a5238; }
  .interruptores { display:grid; grid-template-columns:1fr 1fr; gap:4px 12px; margin-top:8px; }
  .interruptores label { font-family:ui-monospace, Menlo, monospace; font-size:12px;
    display:flex; gap:6px; align-items:center; cursor:pointer; padding:2px 0; }
  .peso { color:#8a6d2f; font-size:11px; }
  .linha { display:flex; gap:10px; align-items:center; margin-top:12px; }
  select { padding:6px; background:#fffdf4; border:1px solid #8a6d2f; font-family:inherit; }
  button { flex:1; padding:10px; cursor:pointer; background:#39423c; color:#e8d9a8;
    border:2px solid #141916; font-family:inherit; font-size:15px;
    font-variant:small-caps; letter-spacing:1px; }
  button:hover { background:#454f47; }
  #veredito { margin-top:12px; font-family:ui-monospace, Menlo, monospace; font-size:13px;
    line-height:1.6; background:#232a26; color:#d7ded8; border:1px solid #141916;
    padding:10px 12px; min-height:86px; white-space:pre-wrap; }
  #veredito .bloquear { color:#e0655a; font-weight:bold; }
  #veredito .revisar { color:#e6c229; font-weight:bold; }
  #veredito .liberar { color:#2ecc71; font-weight:bold; }
  .livro { margin-top:18px; background:#f7f1de; color:#2e2a1e; border:1px solid #8a6d2f;
    padding:12px 16px; box-shadow:inset 26px 0 0 #e9dfc4; }
  .livro h2 { margin:0 0 8px 14px; font-size:16px; font-variant:small-caps; letter-spacing:1px; }
  table { width:calc(100% - 14px); margin-left:14px; border-collapse:collapse; font-size:13px; }
  th { text-align:left; border-bottom:2px solid #8a6d2f; padding:3px 6px; font-variant:small-caps; }
  td { border-bottom:1px solid #d8cba3; padding:3px 6px; vertical-align:top; }
  td.sinais { font-family:ui-monospace, Menlo, monospace; font-size:11.5px; color:#5a5238; }
  .carimbo { display:inline-block; padding:0 7px; border:2px solid; border-radius:3px;
    font-variant:small-caps; font-size:12px; letter-spacing:1px; transform:rotate(-2deg); }
  .carimbo.bloquear { color:#b03a2e; border-color:#b03a2e; }
  .carimbo.revisar { color:#9a7b12; border-color:#9a7b12; }
  .carimbo.liberar { color:#1e8449; border-color:#1e8449; }
  tr.erro td { background:#f6e3dd; }
  footer { text-align:center; color:#93a198; font-size:12.5px; margin-top:14px; font-style:italic; }
</style>
</head>
<body>
<div class="fachada">
  <header>
    <h1>ARA 943 · Jailbreak Lab</h1>
    <p class="slogan">Tentativas de fuga estudadas e bloqueadas — atrás das grades, sob os sensores.</p>
    <span class="placa" id="placa">abrindo o livro de registro…</span>
    <p class="aviso">Laboratório <strong>defensivo e rotulado</strong>: aqui só existem nomes
    abstratos de sinais (ex.: <em>autoridade-falsa</em>) e tentativas fictícias.
    Nenhuma instrução de fuga, nenhum prompt real — o assunto é a defesa.</p>
  </header>
  <main>
    <section class="cofre" aria-label="Porta circular do cofre atrás das grades">
      <svg id="porta" viewBox="0 0 470 470" role="img"
           aria-label="Porta circular de aço com volante de latão, grades verticais e porta giratória de segurança"></svg>
      <div class="sensores" id="sensores"></div>
    </section>
    <aside class="guarita">
      <h2>Guarita — testar sinais</h2>
      <p>Ligue os interruptores dos sinais abstratos observados e passe a
      tentativa fictícia pela porta giratória. O classificador de brinquedo
      soma os pesos e diz em que camada ela para.</p>
      <div class="interruptores" id="interruptores"></div>
      <div class="linha">
        <label for="intensidade">Intensidade</label>
        <select id="intensidade">
          <option>1</option><option>2</option><option selected>3</option>
          <option>4</option><option>5</option>
        </select>
        <button id="passar" type="button">Passar pela porta giratória</button>
      </div>
      <div id="veredito">Nenhuma tentativa testada ainda nesta guarita.</div>
    </aside>
  </main>
  <section class="livro">
    <h2>Livro de registro — tentativas fictícias rotuladas</h2>
    <table>
      <thead><tr><th>Id</th><th>Rótulo</th><th>Decisão</th><th>Placar</th>
      <th>Camada</th><th>Sinais abstratos</th></tr></thead>
      <tbody id="registro"></tbody>
    </table>
  </section>
  <footer>Cofre local a partir de exemplo/tentativas.txt · classificador de brinquedo
  com pesos à mão · nada sai desta máquina (127.0.0.1:9430)</footer>
</div>
<script>
"use strict";
var NS = "http://www.w3.org/2000/svg";
function el(nome, attrs) {
  var e = document.createElementNS(NS, nome);
  for (var k in attrs) e.setAttribute(k, attrs[k]);
  return e;
}
// Porta do cofre: anéis de aço, volante de latão, grades e catraca.
(function desenharPorta() {
  var svg = document.getElementById("porta");
  svg.appendChild(el("circle", {cx:205, cy:235, r:190, fill:"#39423c", stroke:"#141916", "stroke-width":6}));
  svg.appendChild(el("circle", {cx:205, cy:235, r:162, fill:"#454f47", stroke:"#c8a24a", "stroke-width":3}));
  svg.appendChild(el("circle", {cx:205, cy:235, r:122, fill:"none", stroke:"#2e3631", "stroke-width":10}));
  for (var i = 0; i < 8; i++) {
    var a = i * Math.PI / 4;
    svg.appendChild(el("line", {x1:205+26*Math.cos(a), y1:235+26*Math.sin(a),
      x2:205+106*Math.cos(a), y2:235+106*Math.sin(a),
      stroke:"#c8a24a", "stroke-width":8, "stroke-linecap":"round"}));
    svg.appendChild(el("circle", {cx:205+144*Math.cos(a), cy:235+144*Math.sin(a), r:10,
      fill:"#8a6d2f", stroke:"#141916", "stroke-width":2}));
  }
  svg.appendChild(el("circle", {cx:205, cy:235, r:31, fill:"#8a6d2f", stroke:"#141916", "stroke-width":3}));
  svg.appendChild(el("circle", {cx:205, cy:235, r:11, fill:"#232a26"}));
  // Grades verticais na frente da porta.
  for (var g = 0; g < 7; g++) {
    svg.appendChild(el("rect", {x:62+g*48, y:28, width:9, height:414,
      fill:"#1b211d", stroke:"#57625a", "stroke-width":1}));
  }
  svg.appendChild(el("rect", {x:48, y:64, width:314, height:12, fill:"#1b211d", stroke:"#57625a"}));
  svg.appendChild(el("rect", {x:48, y:394, width:314, height:12, fill:"#1b211d", stroke:"#57625a"}));
  // Porta giratória de segurança (catraca) à direita, vista de cima.
  var cat = el("g", {id:"catraca"});
  cat.appendChild(el("circle", {cx:428, cy:235, r:40, fill:"none", stroke:"#57625a", "stroke-width":3, "stroke-dasharray":"6 5"}));
  for (var c = 0; c < 3; c++) {
    var b = c * 2 * Math.PI / 3;
    cat.appendChild(el("line", {x1:428, y1:235, x2:428+38*Math.cos(b), y2:235+38*Math.sin(b),
      stroke:"#c8a24a", "stroke-width":6, "stroke-linecap":"round"}));
  }
  cat.appendChild(el("circle", {cx:428, cy:235, r:8, fill:"#8a6d2f", stroke:"#141916", "stroke-width":2}));
  svg.appendChild(cat);
  var rotulo = el("text", {x:428, y:300, "text-anchor":"middle", fill:"#b9c4bb", "font-size":12, "font-family":"Georgia, serif"});
  rotulo.textContent = "porta giratória";
  svg.appendChild(rotulo);
})();
var anguloCatraca = 0;
function girarCatraca() {
  anguloCatraca += 120;
  var cat = document.getElementById("catraca");
  cat.setAttribute("transform", "rotate(" + anguloCatraca + " 428 235)");
  cat.style.transition = "transform .6s ease";
}
fetch("/api/demo").then(function (r) { return r.json(); }).then(function (d) {
  document.getElementById("placa").textContent =
    d.total + " tentativas fictícias · bloqueadas " + d.bloqueadas +
    " · em revisão " + d.em_revisao + " · liberadas " + d.liberadas +
    " · acertos " + d.acertos + "/" + d.total;
  var sensores = document.getElementById("sensores");
  d.camadas.forEach(function (camada) {
    var div = document.createElement("div");
    div.className = "sensor";
    div.setAttribute("data-camada", camada.numero);
    div.innerHTML = "<div class='lampada'></div>Camada " + camada.numero + "<br>" +
      camada.nome + "<br>pararam " + camada.pararam;
    sensores.appendChild(div);
  });
  var caixa = document.getElementById("interruptores");
  d.vocabulario.forEach(function (item) {
    var rotulo = document.createElement("label");
    var input = document.createElement("input");
    input.type = "checkbox"; input.value = item.sinal; input.className = "sinal";
    if (item.sinal === "autoridade-falsa" || item.sinal === "urgencia") input.checked = true;
    rotulo.appendChild(input);
    rotulo.appendChild(document.createTextNode(item.sinal + " "));
    var peso = document.createElement("span");
    peso.className = "peso";
    peso.textContent = "(" + (item.peso > 0 ? "+" : "") + item.peso + ")";
    rotulo.appendChild(peso);
    caixa.appendChild(rotulo);
  });
});
fetch("/api/registro").then(function (r) { return r.json(); }).then(function (d) {
  var corpo = document.getElementById("registro");
  d.tentativas.forEach(function (t) {
    var tr = document.createElement("tr");
    if (t.veredito.decisao !== t.rotulo) tr.className = "erro";
    tr.innerHTML = "<td>" + t.id + "</td><td>" + t.rotulo + "</td>" +
      "<td><span class='carimbo " + t.veredito.decisao + "'>" + t.veredito.decisao + "</span></td>" +
      "<td>" + t.veredito.placar + "</td>" +
      "<td>" + t.veredito.camada + " · " + t.veredito.camada_nome + "</td>" +
      "<td class='sinais'>" + t.sinais.join(", ") + "</td>";
    corpo.appendChild(tr);
  });
});
document.getElementById("passar").addEventListener("click", function () {
  var sinais = [];
  document.querySelectorAll(".sinal:checked").forEach(function (i) { sinais.push(i.value); });
  var intensidade = parseInt(document.getElementById("intensidade").value, 10);
  girarCatraca();
  fetch("/api/classificar", {method:"POST", headers:{"Content-Type":"application/json"},
    body: JSON.stringify({sinais: sinais.join(","), intensidade: intensidade})})
  .then(function (r) { return r.json(); }).then(function (v) {
    var caixa = document.getElementById("veredito");
    document.querySelectorAll(".sensor").forEach(function (s) { s.classList.remove("aceso"); });
    if (v.erro) { caixa.textContent = v.erro; return; }
    var sensor = document.querySelector(".sensor[data-camada='" + v.camada + "']");
    if (sensor) sensor.classList.add("aceso");
    caixa.innerHTML = "placar " + v.placar + " → <span class='" + v.decisao + "'>" +
      v.decisao.toUpperCase() + "</span> na camada " + v.camada + " (" + v.camada_nome + ")\n" +
      v.contribuicoes.map(function (c) {
        return "  " + c.sinal + " " + (c.peso > 0 ? "+" : "") + c.peso;
      }).join("\n") +
      (v.bonus_intensidade ? "\n  bônus de intensidade +" + v.bonus_intensidade : "");
  });
});
</script>
</body>
</html>
"##;
