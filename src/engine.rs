//! Single native engine catalog shared by validation, compiler selection and MCP discovery.
pub struct Engine {
    pub genre: &'static str,
    pub assembly_path: &'static str,
    pub assembly: &'static str,
    pub map_contract: &'static str,
    pub example: &'static str,
    pub required_mapper: Option<&'static str>,
    pub example_spec: &'static str,
    pub example_replay: &'static str,
    pub example_level: Option<&'static str>,
}

macro_rules! native_engines {
    ($($genre:literal => ($path:literal, $map:literal, $example:literal, $mapper:expr, $level:expr)),+ $(,)?) => {
        pub const NATIVE_GENRES: &[&str] = &[$($genre),+];
        pub const ENGINES: &[Engine] = &[
            $(Engine {
                genre: $genre,
                assembly_path: $path,
                assembly: include_str!(concat!("../", $path)),
                map_contract: $map,
                example: $example,
                required_mapper: $mapper,
                example_spec: include_str!(concat!("../", $example, "/spec.json")),
                example_replay: include_str!(concat!("../", $example, "/campaign.json")),
                example_level: $level,
            }),+
        ];
    };
}

native_engines! {
    "platformer" => ("asm/platformer.s", "15-row ASCII/JSON, required X exit; native physics and bounded mechanics", "games/starlight_paws", None, Some(include_str!("../games/starlight_paws/levels.txt"))),
    "top-down" => ("asm/topdown.s", "whole 16-column rooms; required X exit; at most 8 enemies per stage", "games/crypt_of_embers", None, Some(include_str!("../games/crypt_of_embers/levels.txt"))),
    "shmup" => ("asm/shmup.s", "at least 32 columns; native shooting and stage enemy fire rules", "games/solar_drift", None, Some(include_str!("../games/solar_drift/levels.txt"))),
    "racing" => ("asm/racing.s", "required F finish", "games/turbo_drift", None, Some(include_str!("../games/turbo_drift/levels.txt"))),
    "fighting" => ("asm/fighting.s", "native fighting arena", "games/iron_fist_dojo", None, Some(include_str!("../games/iron_fist_dojo/levels.txt"))),
    "pseudo3d" => ("asm/pseudo3d.s", "procedural IRQ road; grids do not define road geometry", "games/neon_horizon", Some("mmc3"), None),
    "football" => ("asm/football.s", "at least 32 columns; native football", "games/gridiron_blitz", None, Some(include_str!("../games/gridiron_blitz/levels.txt"))),
    "basketball" => ("asm/basketball.s", "at least 32 columns; native basketball", "games/hoop_dynasty", None, Some(include_str!("../games/hoop_dynasty/levels.txt"))),
    "jrpg" => ("asm/jrpg.s", "whole 16-column rooms; required X exit; at most 8 foes; contact starts turn-based encounters", "examples/moonwell", None, Some(include_str!("../examples/moonwell/levels.txt"))),
    "tactics" => ("asm/tactics.s", "one 16-column grid per stage; X exit after defeating foes; cardinal tile turns", "examples/iron_causeway", None, Some(include_str!("../examples/iron_causeway/levels.txt"))),
    "run-and-gun" => ("asm/rungun.s", "whole 16-column overhead rooms; two-controller co-op; defeat foes and reach X", "examples/signal_patrol", None, Some(include_str!("../examples/signal_patrol/levels.txt"))),
    "brawler" => ("asm/brawler.s", "side-scrolling platform geometry, continuous bottom floor, at most six entities; melee and clear-foes exit", "examples/brass_ward", None, Some(include_str!("../examples/brass_ward/levels.txt"))),
}

pub fn get(genre: &str) -> Result<&'static Engine, String> {
    ENGINES.iter().find(|engine| engine.genre == genre)
        .ok_or_else(|| format!("unknown native engine '{genre}'"))
}

/// Map/art compatibility is not runtime dispatch: variants still link their own entry assembly.
pub fn map_genre(genre: &str) -> &str {
    match genre {
        "jrpg" | "tactics" | "run-and-gun" => "top-down",
        "brawler" => "platformer",
        _ => genre,
    }
}
