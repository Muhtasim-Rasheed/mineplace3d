use common::mod_id::ModId;
use fxhash::FxHashMap;
use wasmtime::{
    Config, Engine, Store, StoreLimitsBuilder,
    component::{Component, HasSelf, Linker},
};
use wasmtime_wasi::{ResourceTable, WasiCtxBuilder};

use crate::{
    Mp3dMod, loaded_mod::LoadedMod, manifest::Manifest, mod_source::ModSource, mod_state::ModState,
};

pub struct ModHost {
    engine: Engine,
    linker: Linker<ModState>,
    loaded: FxHashMap<String, LoadedMod>,
}

impl ModHost {
    pub fn new() -> anyhow::Result<Self> {
        let engine = Engine::new(Config::new().consume_fuel(true).wasm_component_model(true))?;
        let mut linker = Linker::<ModState>::new(&engine);
        crate::mp3d::api::host::add_to_linker::<_, HasSelf<_>>(&mut linker, |state| state)?;
        wasmtime_wasi::p2::add_to_linker_sync(&mut linker)?;
        Ok(Self {
            engine,
            linker,
            loaded: FxHashMap::default(),
        })
    }

    pub fn load(&mut self, c: Vec<Candidate>) -> anyhow::Result<()> {
        for c in sort_mods(c)? {
            self.load_one(c)?;
        }
        Ok(())
    }

    fn load_one(&mut self, c: Candidate) -> anyhow::Result<()> {
        let component = Component::new(&self.engine, c.src.read("mod.wasm")?)?;
        let state = ModState {
            wasi: WasiCtxBuilder::new().build(),
            table: ResourceTable::new(),
            limits: StoreLimitsBuilder::new()
                .memory_size(64 * 1024 * 1024) // 64 MiB
                .build(),
            mod_id: c.manifest.id(),
        };
        let mut store = Store::new(&self.engine, state);
        store.limiter(|s| &mut s.limits);
        store.set_fuel(10_000_000)?;
        let bindings = Mp3dMod::instantiate(&mut store, &component, &self.linker)?;
        let loaded_mod = LoadedMod { store, bindings };
        self.loaded.insert(c.manifest.name.clone(), loaded_mod);
        log::info!("Loaded mod {}", c.manifest.name);
        Ok(())
    }

    pub fn init(&mut self) -> anyhow::Result<()> {
        log::info!("Initializing all mods ({})", self.loaded.len());
        for loaded_mod in self.loaded.values_mut() {
            loaded_mod.init()?;
        }
        Ok(())
    }
}

pub struct Candidate {
    pub manifest: Manifest,
    pub src: ModSource,
}

impl Candidate {
    pub fn new(src: ModSource) -> anyhow::Result<Self> {
        let manifest = toml::from_slice::<Manifest>(&src.read("mod.toml")?)?;
        Ok(Self { manifest, src })
    }
}

fn sort_mods(mut candidates: Vec<Candidate>) -> anyhow::Result<Vec<Candidate>> {
    let mut by_id: FxHashMap<ModId, usize> = FxHashMap::default();
    for (i, c) in candidates.iter().enumerate() {
        let id = c.manifest.id();
        anyhow::ensure!(id.is_valid(), "invalid mod id {id}");
        anyhow::ensure!(
            by_id.insert(id.clone(), i).is_none(),
            "duplicate mod id {id}"
        );
    }

    #[derive(Clone, Copy, PartialEq)]
    enum State {
        Unvisited,
        Visiting,
        Done,
    }
    let mut state = vec![State::Unvisited; candidates.len()];
    let mut order = Vec::with_capacity(candidates.len());

    fn visit(
        i: usize,
        cands: &[Candidate],
        by_id: &FxHashMap<ModId, usize>,
        state: &mut [State],
        order: &mut Vec<usize>,
        stack: &mut Vec<ModId>,
    ) -> anyhow::Result<()> {
        match state[i] {
            State::Done => return Ok(()),
            State::Visiting => {
                stack.push(cands[i].manifest.id());
                anyhow::bail!(
                    "dependency cycle: {}",
                    stack
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(" -> ")
                );
            }
            State::Unvisited => {}
        }
        state[i] = State::Visiting;
        stack.push(cands[i].manifest.id());
        for (dep_name, dep_ver) in &cands[i].manifest.dependencies {
            let dep_id = ModId {
                name: dep_name.clone(),
                version: dep_ver.clone(),
            };
            let &j = by_id.get(&dep_id).ok_or_else(|| {
                anyhow::anyhow!(
                    "mod {} requires missing mod {dep_id}",
                    cands[i].manifest.id()
                )
            })?;
            visit(j, cands, by_id, state, order, stack)?;
        }
        stack.pop();
        state[i] = State::Done;
        order.push(i);
        Ok(())
    }

    for i in 0..candidates.len() {
        visit(
            i,
            &candidates,
            &by_id,
            &mut state,
            &mut order,
            &mut Vec::new(),
        )?;
    }

    let mut slots: Vec<Option<Candidate>> = candidates.drain(..).map(Some).collect();
    Ok(order
        .into_iter()
        .map(|i| slots[i].take().unwrap())
        .collect())
}
