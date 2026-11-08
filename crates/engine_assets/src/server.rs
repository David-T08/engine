use std::collections::HashMap;
use std::path::{Path, PathBuf};

use engine_util::{Id, IdCounter};

use crate::image::Wrap;
use crate::{AssetResult, Filter, Handle, Image, Material, Mesh, Model, RawModel};

pub struct AssetStore<T, S = ()> {
    assets: HashMap<Handle<T>, T>,
    paths: HashMap<PathBuf, Handle<T>>,
    states: HashMap<Handle<T>, LoadState>,
    pending: Vec<(Handle<T>, PathBuf, S)>,
    newly_loaded: Vec<Handle<T>>,
    ids: IdCounter,
}

impl<T, S> Default for AssetStore<T, S> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LoadState {
    Pending,
    Loaded,
    Failed,
}

impl<T, S> AssetStore<T, S> {
    pub fn new() -> Self {
        Self {
            assets: HashMap::new(),
            paths: HashMap::new(),
            states: HashMap::new(),
            pending: Vec::new(),
            newly_loaded: Vec::new(),
            ids: IdCounter::new(),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Handle<T>, &T)> {
        self.assets.iter().map(|(handle, asset)| (*handle, asset))
    }

    pub fn take_newly_loaded(&mut self) -> Vec<Handle<T>> {
        std::mem::take(&mut self.newly_loaded)
    }

    pub fn get(&self, handle: Handle<T>) -> Option<&T> {
        self.assets.get(&handle)
    }

    pub fn add(&mut self, asset: T) -> Handle<T> {
        let handle = Handle::from_raw(self.ids.next());

        self.assets.insert(handle, asset);
        self.states.insert(handle, LoadState::Loaded);
        self.newly_loaded.push(handle);

        handle
    }

    fn request(&mut self, path: PathBuf, settings: S) -> Handle<T> {
        if let Some(&handle) = self.paths.get(&path) {
            return handle;
        }

        let handle = Handle::from_raw(self.ids.next());

        self.paths.insert(path.clone(), handle);
        self.states.insert(handle, LoadState::Pending);
        self.pending.push((handle, path.clone(), settings));

        log::debug!("queued {} to load, handle: {handle}", path.display());

        handle
    }

    pub fn process_pending(&mut self, mut load: impl FnMut(&Path, &S) -> AssetResult<T>) {
        for (handle, path, settings) in std::mem::take(&mut self.pending) {
            match load(&path, &settings) {
                Ok(asset) => {
                    self.assets.insert(handle, asset);
                    self.states.insert(handle, LoadState::Loaded);
                    self.newly_loaded.push(handle);
                }
                Err(err) => {
                    log::error!("failed to load {}: {err}", path.display());
                    self.states.insert(handle, LoadState::Failed);
                }
            }
        }
    }

    pub fn load_state(&self, handle: Handle<T>) -> Option<LoadState> {
        self.states.get(&handle).copied()
    }
}

#[derive(Default)]
pub struct AssetServer {
    pub models: AssetStore<Model>,
    pub images: AssetStore<Image, Filter>,

    pub default_filter: Filter,
}

impl AssetServer {
    pub fn new(default_filter: Filter) -> Self {
        Self {
            models: AssetStore::new(),
            images: AssetStore::new(),

            default_filter,
        }
    }

    pub fn process_pending(&mut self) {
        let images = &mut self.images;

        self.models.process_pending(|path: &Path, settings: &()| {
            let raw = crate::mesh::load_obj(path)?;
            Ok(resolve_model(raw, images, self.default_filter))
        });

        self.images.process_pending(|path: &Path, settings| {
            crate::image::load_image(path, *settings, Wrap::default())
        });
    }

    pub fn add_model(&mut self, model: Model) -> Handle<Model> {
        self.models.add(model)
    }
    
    pub fn add_mesh(&mut self, mesh: Mesh) -> Handle<Model> {
        self.models.add(Model::from_mesh(mesh))
    }

    pub fn load_model(&mut self, path: impl AsRef<Path>) -> Handle<Model> {
        self.models.request(path.as_ref().to_path_buf(), ())
    }

    pub fn load_image(&mut self, path: impl AsRef<Path>) -> Handle<Image> {
        self.images
            .request(path.as_ref().to_path_buf(), self.default_filter)
    }

    pub fn load_image_with(&mut self, path: impl AsRef<Path>, filter: Filter) -> Handle<Image> {
        self.images.request(path.as_ref().to_path_buf(), filter)
    }
}

fn resolve_model(
    raw: RawModel,
    images: &mut AssetStore<Image, Filter>,
    default_filter: Filter,
) -> Model {
    let materials = raw
        .materials
        .into_iter()
        .map(|m| Material {
            name: m.name,
            diffuse_texture: m.diffuse_path.map(|path| {
                log::debug!("request load embedded texture: {}", path.display());
                images.request(path, default_filter)
            }),
        })
        .collect();

    Model {
        meshes: raw.meshes,
        materials,
    }
}
