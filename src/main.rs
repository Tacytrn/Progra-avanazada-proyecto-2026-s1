use std::collections::{HashMap, HashSet, VecDeque};

// =====================================================
// Proyecto: Búsqueda de rutas para combate de incendios
// Parte implementada: Grafo + BFS
// =====================================================

// Una arista representa un camino entre dos zonas.
// Tiene destino, distancia y riesgo.
#[derive(Debug, Clone)]
struct Arista {
    destino: String,
    distancia: u32,
    riesgo: u32,
}

// El grafo se representa con listas de adyacencia.
// Cada nodo tiene una lista de caminos hacia otros nodos.
struct Grafo {
    adyacencias: HashMap<String, Vec<Arista>>,
}

impl Grafo {
    // Crea un grafo vacío
    fn nuevo() -> Self {
        Grafo {
            adyacencias: HashMap::new(),
        }
    }

    // Agrega una ruta entre dos zonas.
    // Como son caminos transitables en ambos sentidos,
    // se agrega origen -> destino y destino -> origen.
    fn agregar_ruta(&mut self, origen: &str, destino: &str, distancia: u32, riesgo: u32) {
        let arista_ida = Arista {
            destino: destino.to_string(),
            distancia,
            riesgo,
        };

        let arista_vuelta = Arista {
            destino: origen.to_string(),
            distancia,
            riesgo,
        };

        self.adyacencias
            .entry(origen.to_string())
            .or_insert(Vec::new())
            .push(arista_ida);

        self.adyacencias
            .entry(destino.to_string())
            .or_insert(Vec::new())
            .push(arista_vuelta);
    }

    // BFS: búsqueda en anchura.
    // Busca un camino desde el nodo inicial hasta el objetivo.
    fn bfs(&self, inicio: &str, objetivo: &str) -> Option<Vec<String>> {
        let mut cola: VecDeque<String> = VecDeque::new();
        let mut visitados: HashSet<String> = HashSet::new();

        // Guarda desde dónde llegamos a cada nodo.
        // Sirve para reconstruir el camino final.
        let mut padres: HashMap<String, String> = HashMap::new();

        cola.push_back(inicio.to_string());
        visitados.insert(inicio.to_string());

        println!("=== BÚSQUEDA BFS ===");
        println!("Inicio: {}", inicio);
        println!("Objetivo: {}", objetivo);
        println!();

        while let Some(actual) = cola.pop_front() {
            println!("Visitando nodo: {}", actual);

            if actual == objetivo {
                println!("Objetivo encontrado: {}", objetivo);
                return Some(reconstruir_camino(inicio, objetivo, &padres));
            }

            if let Some(vecinos) = self.adyacencias.get(&actual) {
                for arista in vecinos {
                    let vecino = &arista.destino;

                    if !visitados.contains(vecino) {
                        println!(
                            "  Agregando vecino: {} | distancia: {} km | riesgo: {}",
                            vecino, arista.distancia, arista.riesgo
                        );

                        visitados.insert(vecino.clone());
                        padres.insert(vecino.clone(), actual.clone());
                        cola.push_back(vecino.clone());
                    }
                }
            }

            println!();
        }

        None
    }
}

// Reconstruye el camino desde el objetivo hacia atrás,
// usando el mapa de padres.
fn reconstruir_camino(
    inicio: &str,
    objetivo: &str,
    padres: &HashMap<String, String>,
) -> Vec<String> {
    let mut camino: Vec<String> = Vec::new();
    let mut actual = objetivo.to_string();

    camino.push(actual.clone());

    while actual != inicio {
        if let Some(padre) = padres.get(&actual) {
            actual = padre.clone();
            camino.push(actual.clone());
        } else {
            break;
        }
    }

    camino.reverse();
    camino
}

fn main() {
    // Creamos el grafo del territorio
    let mut grafo = Grafo::nuevo();

    // =====================================================
    // Datos de ejemplo basados en una zona de interfaz
    // urbano-forestal.
    //
    // distancia: kilómetros aproximados
    // riesgo:
    // 1 = bajo
    // 2 = medio
    // 3 = alto
    // =====================================================

    grafo.agregar_ruta("Base Brigada", "El Canelo", 4, 2);
    grafo.agregar_ruta("Base Brigada", "La Obra", 5, 1);
    grafo.agregar_ruta("El Canelo", "San Jose Centro", 3, 2);
    grafo.agregar_ruta("La Obra", "San Jose Centro", 4, 1);
    grafo.agregar_ruta("San Jose Centro", "Camino El Volcan", 6, 2);
    grafo.agregar_ruta("Camino El Volcan", "Zona Riesgo Alto", 5, 3);
    grafo.agregar_ruta("Zona Riesgo Alto", "Foco Incendio", 2, 3);
    grafo.agregar_ruta("San Jose Centro", "Punto Agua", 3, 1);
    grafo.agregar_ruta("Punto Agua", "Foco Incendio", 6, 2);

    let inicio = "Base Brigada";
    let objetivo = "Foco Incendio";

    match grafo.bfs(inicio, objetivo) {
        Some(camino) => {
            println!("=== CAMINO ENCONTRADO POR BFS ===");
            println!("{}", camino.join(" -> "));
        }
        None => {
            println!("No se encontró un camino hacia el foco de incendio.");
        }
    }
}