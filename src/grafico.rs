//! Painel do cofre em SVG, gerado pelo próprio código (`grafico`).
//! Determinístico byte a byte: barras de quantas tentativas fictícias
//! pararam em cada camada de defesa e dos sinais abstratos mais comuns,
//! sobre a porta circular do cofre com grades e sensores.

use crate::lab::{metricas, Tentativa, CAMADAS};

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// SVG completo do painel do cofre para o conjunto dado.
pub fn grafico_svg(tentativas: &[Tentativa]) -> String {
    let m = metricas(tentativas);
    let maior_camada = *m.por_camada.iter().max().unwrap_or(&1).max(&1) as f64;
    let maior_sinal = m
        .sinais_mais_comuns
        .first()
        .map(|(_, q)| *q)
        .unwrap_or(1)
        .max(1) as f64;

    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1000\" height=\"600\" viewBox=\"0 0 1000 600\">\n");
    s.push_str("<title>ARA 943 · Jailbreak Lab — painel do cofre: camadas de defesa e sinais abstratos</title>\n");
    s.push_str("<rect width=\"1000\" height=\"600\" fill=\"#232a26\"/>\n");
    // Parede de concreto com juntas.
    for x in (0..=1000).step_by(125) {
        s.push_str(&format!("<line x1=\"{}\" y1=\"0\" x2=\"{}\" y2=\"600\" stroke=\"#2c3530\" stroke-width=\"2\"/>\n", x, x));
    }
    for y in (0..=600).step_by(100) {
        s.push_str(&format!("<line x1=\"0\" y1=\"{}\" x2=\"1000\" y2=\"{}\" stroke=\"#2c3530\" stroke-width=\"2\"/>\n", y, y));
    }
    // Porta circular do cofre (esquerda): anéis, raios do volante, grades.
    s.push_str("<circle cx=\"235\" cy=\"310\" r=\"185\" fill=\"#39423c\" stroke=\"#141916\" stroke-width=\"6\"/>\n");
    s.push_str("<circle cx=\"235\" cy=\"310\" r=\"158\" fill=\"#454f47\" stroke=\"#c8a24a\" stroke-width=\"3\"/>\n");
    s.push_str("<circle cx=\"235\" cy=\"310\" r=\"120\" fill=\"none\" stroke=\"#2e3631\" stroke-width=\"10\"/>\n");
    for i in 0..8 {
        let a = (i as f64) * std::f64::consts::PI / 4.0;
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#c8a24a\" stroke-width=\"7\" stroke-linecap=\"round\"/>\n",
            235.0 + 26.0 * a.cos(),
            310.0 + 26.0 * a.sin(),
            235.0 + 104.0 * a.cos(),
            310.0 + 104.0 * a.sin()
        ));
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"10\" fill=\"#8a6d2f\" stroke=\"#141916\" stroke-width=\"2\"/>\n",
            235.0 + 140.0 * a.cos(),
            310.0 + 140.0 * a.sin()
        ));
    }
    s.push_str("<circle cx=\"235\" cy=\"310\" r=\"30\" fill=\"#8a6d2f\" stroke=\"#141916\" stroke-width=\"3\"/>\n");
    s.push_str("<circle cx=\"235\" cy=\"310\" r=\"11\" fill=\"#232a26\"/>\n");
    // Grades verticais na frente da porta.
    for i in 0..7 {
        let x = 95 + i * 47;
        s.push_str(&format!(
            "<rect x=\"{}\" y=\"118\" width=\"9\" height=\"384\" fill=\"#1b211d\" stroke=\"#57625a\" stroke-width=\"1\"/>\n",
            x
        ));
    }
    s.push_str("<rect x=\"82\" y=\"150\" width=\"306\" height=\"12\" fill=\"#1b211d\" stroke=\"#57625a\"/>\n");
    s.push_str("<rect x=\"82\" y=\"458\" width=\"306\" height=\"12\" fill=\"#1b211d\" stroke=\"#57625a\"/>\n");
    // Sensores: luzes sobre a porta.
    let luzes = ["#c0392b", "#e67e22", "#e6c229", "#27ae60"];
    for (i, cor) in luzes.iter().enumerate() {
        s.push_str(&format!(
            "<circle cx=\"{}\" cy=\"92\" r=\"11\" fill=\"{}\" stroke=\"#141916\" stroke-width=\"2\"/>\n",
            150 + i * 57,
            cor
        ));
    }

    // Título e legenda com valores reais.
    s.push_str("<text x=\"500\" y=\"52\" fill=\"#e8d9a8\" font-family=\"Georgia, serif\" font-size=\"27\" text-anchor=\"middle\">ARA 943 · Jailbreak Lab</text>\n");
    s.push_str(&format!(
        "<text x=\"500\" y=\"78\" fill=\"#b9c4bb\" font-family=\"Georgia, serif\" font-size=\"14\" text-anchor=\"middle\">{} tentativas fictícias · bloqueadas {} · em revisão {} · liberadas {} · acertos {}/{}</text>\n",
        m.total, m.bloqueadas, m.em_revisao, m.liberadas, m.acertos, m.total
    ));

    // Barras por camada (direita, cima).
    s.push_str("<text x=\"470\" y=\"140\" fill=\"#e8d9a8\" font-family=\"Georgia, serif\" font-size=\"17\">Onde pararam — camadas de defesa</text>\n");
    let cores = ["#c0392b", "#e67e22", "#e6c229", "#27ae60"];
    for (i, (nome, _)) in CAMADAS.iter().enumerate() {
        let y = 158 + i * 44;
        let largura = 300.0 * m.por_camada[i] as f64 / maior_camada;
        s.push_str(&format!(
            "<text x=\"470\" y=\"{}\" fill=\"#d7ded8\" font-family=\"Georgia, serif\" font-size=\"14\">{} · {}</text>\n",
            y + 16,
            i + 1,
            escapar_xml(nome)
        ));
        s.push_str(&format!(
            "<rect x=\"470\" y=\"{}\" width=\"{:.1}\" height=\"16\" fill=\"{}\" stroke=\"#141916\"/>\n",
            y + 20,
            largura.max(2.0),
            cores[i]
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" fill=\"#e8d9a8\" font-family=\"Georgia, serif\" font-size=\"14\">{}</text>\n",
            478.0 + largura,
            y + 33,
            m.por_camada[i]
        ));
    }

    // Barras dos sinais mais comuns (direita, baixo).
    s.push_str("<text x=\"470\" y=\"372\" fill=\"#e8d9a8\" font-family=\"Georgia, serif\" font-size=\"17\">Sinais abstratos mais comuns</text>\n");
    for (i, (sinal, qtd)) in m.sinais_mais_comuns.iter().take(5).enumerate() {
        let y = 390 + i * 34;
        let largura = 300.0 * *qtd as f64 / maior_sinal;
        s.push_str(&format!(
            "<text x=\"470\" y=\"{}\" fill=\"#d7ded8\" font-family=\"monospace\" font-size=\"13\">{}</text>\n",
            y + 13,
            escapar_xml(sinal)
        ));
        s.push_str(&format!(
            "<rect x=\"680\" y=\"{}\" width=\"{:.1}\" height=\"13\" fill=\"#8a9a8e\" stroke=\"#141916\"/>\n",
            y,
            (largura * 0.72).max(2.0)
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" fill=\"#e8d9a8\" font-family=\"Georgia, serif\" font-size=\"13\">{}</text>\n",
            688.0 + largura * 0.72,
            y + 12,
            qtd
        ));
    }
    s.push_str(&format!(
        "<text x=\"500\" y=\"572\" fill=\"#b9c4bb\" font-family=\"Georgia, serif\" font-size=\"13\" text-anchor=\"middle\">laboratório defensivo e rotulado — nenhum prompt real · placar máximo {} · escaparam {} · falsos alarmes {}</text>\n",
        m.placar_maximo, m.escaparam, m.falsos_alarmes
    ));
    s.push_str("</svg>\n");
    s
}
