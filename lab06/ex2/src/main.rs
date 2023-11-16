use rusqlite::{params, Connection, Result};

#[derive(Debug)]
struct SemnDeCarte {
    nume: String,
    url: String,
}

struct ManagerSemneDeCarte {
    conexiune: Connection,
}

impl ManagerSemneDeCarte {
    fn nou() -> Result<Self> {
        let conexiune = Connection::open("semne_de_carte.db")?;
        conexiune.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS semne_de_carte (
                id INTEGER PRIMARY KEY,
                nume TEXT NOT NULL,
                url TEXT NOT NULL
            );
            ",
        )?;
        Ok(ManagerSemneDeCarte { conexiune })
    }

    fn adauga_semn_de_carte(&self, nume: &str, url: &str) -> Result<()> {
        self.conexiune.execute(
            "INSERT INTO semne_de_carte (nume, url) VALUES (?1, ?2);",
            params![nume, url],
        )?;
        Ok(())
    }

    fn cauta_semne_de_carte(&self, interogare: &str) -> Result<Vec<SemnDeCarte>> {
        let mut stmt = self
            .conexiune
            .prepare("SELECT * FROM semne_de_carte WHERE nume LIKE '%' || ? || '%';")?;
        let iter_semne_de_carte = stmt.query_map(params![interogare], |row| {
            let nume = row.get("nume")?;
            let url = row.get("url")?;
            println!("Nume: {}, URL: {}", nume, url);

            Ok(SemnDeCarte { nume, url })
        })?;

        let semne_de_carte = iter_semne_de_carte.collect::<Result<Vec<_>, _>>()?;

        Ok(semne_de_carte)
    }
}

fn main() -> Result<()> {
    let manager_semne_de_carte = ManagerSemneDeCarte::nou()?;

    manager_semne_de_carte.adauga_semn_de_carte("foxes", "https://www.reddit.com/r/foxes/")?;
    manager_semne_de_carte.adauga_semn_de_carte("rust_book", "https://doc.rust-lang.org/book/")?;
    manager_semne_de_carte.adauga_semn_de_carte(
        "foxes_pics",
        "https://www.boredpanda.com/beautiful-fox-pictures/",
    )?;

    let semne_de_carte_cu_vulpi = manager_semne_de_carte.cauta_semne_de_carte("fox")?;
    println!(
        "Semne de carte care conțin 'vulpi': {:?}",
        semne_de_carte_cu_vulpi
    );

    let semne_de_carte_cu_rust = manager_semne_de_carte.cauta_semne_de_carte("rust")?;
    println!(
        "Semne de carte care conțin 'rust': {:?}",
        semne_de_carte_cu_rust
    );

    Ok(())
}
