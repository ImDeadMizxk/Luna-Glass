use crate::models::{AppData, CategoriaSintoma, PrediccionCiclo, RegistroCiclo, SintomaCatalogo};
use chrono::{Duration, Local, NaiveDate};

pub fn catalogo_sintomas_inicial() -> Vec<SintomaCatalogo> {
    let items = [
        // Físicos
        ("colicos", "Cólicos", CategoriaSintoma::Fisico),
        ("dolor_cabeza", "Dolor de cabeza", CategoriaSintoma::Fisico),
        ("dolor_espalda", "Dolor lumbar", CategoriaSintoma::Fisico),
        ("sensibilidad_pecho", "Pechos sensibles", CategoriaSintoma::Fisico),
        ("hinchazon", "Hinchazón", CategoriaSintoma::Fisico),
        ("mareos", "Mareos", CategoriaSintoma::Fisico),
        // Emocionales
        ("feliz", "Feliz / Tranquila", CategoriaSintoma::Emocional),
        ("irritable", "Irritable", CategoriaSintoma::Emocional),
        ("ansiosa", "Ansiedad", CategoriaSintoma::Emocional),
        ("sensible", "Muy sensible", CategoriaSintoma::Emocional),
        ("triste", "Baja de ánimo", CategoriaSintoma::Emocional),
        // Sueño y energía
        ("energia_alta", "Energía alta", CategoriaSintoma::SuenoEnergia),
        ("fatiga", "Fatiga / Cansancio", CategoriaSintoma::SuenoEnergia),
        ("insomnio", "Insomnio", CategoriaSintoma::SuenoEnergia),
        ("sueno_profundo", "Mucho sueño", CategoriaSintoma::SuenoEnergia),
        // Piel y digestivo
        ("acne", "Brotes / Acné", CategoriaSintoma::PielDigestivo),
        ("antojos", "Antojos", CategoriaSintoma::PielDigestivo),
        ("nauseas", "Náuseas", CategoriaSintoma::PielDigestivo),
        ("estrenimiento", "Estreñimiento", CategoriaSintoma::PielDigestivo),
    ];

    items
        .into_iter()
        .map(|(id, nombre, categoria)| SintomaCatalogo {
            id: id.to_string(),
            nombre: nombre.to_string(),
            categoria,
            personalizado: false,
        })
        .collect()
}

/// Calcula un promedio ponderado de los últimos 6 ciclos válidos (21 a 45 días)
/// dando más peso a los ciclos más recientes para acercarse lo máximo posible al patrón real.
pub fn calcular_ciclo_promedio(ciclos: &[RegistroCiclo], base: i64) -> i64 {
    if ciclos.len() < 2 {
        return base.clamp(21, 45);
    }

    let mut ordenados = ciclos.to_vec();
    ordenados.sort_by_key(|c| c.inicio);

    let mut duraciones = Vec::new();
    for pair in ordenados.windows(2) {
        let diff = (pair[1].inicio - pair[0].inicio).num_days();
        if (21..=45).contains(&diff) {
            duraciones.push(diff);
        }
    }

    if duraciones.is_empty() {
        return base.clamp(21, 45);
    }

    let ultimos: Vec<i64> = duraciones.into_iter().rev().take(6).collect();
    let mut suma_ponderada = 0.0_f64;
    let mut peso_total = 0.0_f64;

    for (i, d) in ultimos.iter().enumerate() {
        // El ciclo más reciente pesa más (6, 5, 4, 3, 2, 1)
        let peso = (ultimos.len() - i) as f64;
        suma_ponderada += (*d as f64) * peso;
        peso_total += peso;
    }

    (suma_ponderada / peso_total).round() as i64
}

pub fn calcular_periodo_promedio(ciclos: &[RegistroCiclo], base: i64) -> i64 {
    let mut duraciones = Vec::new();
    for c in ciclos {
        if let Some(fin) = c.fin {
            let d = (fin - c.inicio).num_days() + 1;
            if (2..=10).contains(&d) {
                duraciones.push(d);
            }
        }
    }

    if duraciones.is_empty() {
        return base.clamp(2, 10);
    }

    let suma: i64 = duraciones.iter().sum();
    (suma as f64 / duraciones.len() as f64).round() as i64
}

pub fn calcular_prediccion(data: &AppData) -> PrediccionCiclo {
    let hoy = Local::now().date_naive();
    let ciclo_prom = calcular_ciclo_promedio(&data.ciclos, data.ajustes.duracion_ciclo_base);
    let periodo_prom = calcular_periodo_promedio(&data.ciclos, data.ajustes.duracion_periodo_base);
    let fase_lutea = data.ajustes.fase_lutea_dias.clamp(10, 16);

    let ultimo_inicio = data
        .ciclos
        .iter()
        .map(|c| c.inicio)
        .max()
        .unwrap_or(hoy);

    let dia_actual_ciclo = (hoy - ultimo_inicio).num_days() + 1;
    let proximo_periodo = ultimo_inicio + Duration::days(ciclo_prom);
    let dias_para_periodo = (proximo_periodo - hoy).num_days();

    let dia_ovulacion = proximo_periodo - Duration::days(fase_lutea);
    let fertil_inicio = dia_ovulacion - Duration::days(5);
    let fertil_fin = dia_ovulacion + Duration::days(1);

    let en_periodo_hoy = data.ciclos.iter().any(|c| {
        if let Some(fin) = c.fin {
            hoy >= c.inicio && hoy <= fin
        } else {
            hoy >= c.inicio && hoy < c.inicio + Duration::days(periodo_prom)
        }
    });

    let en_ventana_fertil_hoy = hoy >= fertil_inicio && hoy <= fertil_fin;

    let fase_nombre = if en_periodo_hoy {
        "Fase menstrual"
    } else if hoy == dia_ovulacion {
        "Día de ovulación"
    } else if en_ventana_fertil_hoy {
        "Ventana fértil"
    } else if hoy < fertil_inicio {
        "Fase folicular"
    } else if dias_para_periodo >= 0 {
        "Fase lútea"
    } else {
        "Retraso estimado"
    };

    PrediccionCiclo {
        dia_actual_ciclo: dia_actual_ciclo.max(1),
        ciclo_promedio_dias: ciclo_prom,
        periodo_promedio_dias: periodo_prom,
        proximo_periodo,
        dias_para_periodo,
        dia_ovulacion,
        fertil_inicio,
        fertil_fin,
        en_periodo_hoy,
        en_ventana_fertil_hoy,
        fase_nombre,
    }
}

pub fn fecha_key(fecha: NaiveDate) -> String {
    fecha.format("%Y-%m-%d").to_string()
}

pub fn esta_en_periodo_confirmado(data: &AppData, fecha: NaiveDate) -> bool {
    let periodo_prom = calcular_periodo_promedio(&data.ciclos, data.ajustes.duracion_periodo_base);
    data.ciclos.iter().any(|c| {
        if let Some(fin) = c.fin {
            fecha >= c.inicio && fecha <= fin
        } else {
            fecha >= c.inicio && fecha < c.inicio + Duration::days(periodo_prom)
        }
    })
}

pub fn esta_en_periodo_estimado(data: &AppData, fecha: NaiveDate) -> bool {
    let pred = calcular_prediccion(data);
    fecha >= pred.proximo_periodo && fecha < pred.proximo_periodo + Duration::days(pred.periodo_promedio_dias)
}
