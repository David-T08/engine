use std::ops::Range;

use engine_util::Id;

use crate::DrawList;
use crate::ids::*;
use crate::instance::InstanceRaw;

pub(crate) struct Batch {
    pub mesh: MeshId,
    pub texture: TextureId,
    pub instances: Range<u32>,
}

#[inline]
fn sort_key(texture: TextureId, mesh: MeshId) -> u64 {
    ((texture.raw().get() as u64) << 32) | mesh.raw().get() as u64
}

pub(crate) fn prepare_batches(
    draw_list: &DrawList,
    order: &mut Vec<(u64, u32)>,
    raws: &mut Vec<InstanceRaw>,
    batches: &mut Vec<Batch>,
) {
    order.clear();
    raws.clear();
    batches.clear();

    order.extend(
        draw_list
            .meshes
            .iter()
            .enumerate()
            .map(|(i, m)| (sort_key(m.texture, m.mesh), i as u32)),
    );
    order.sort_unstable_by_key(|&(key, _)| key);

    for &(_, i) in order.iter() {
        let m = &draw_list.meshes[i as usize];
        let slot = raws.len() as u32;
        raws.push(m.to_raw());

        match batches.last_mut() {
            Some(b) if b.mesh == m.mesh && b.texture == m.texture => {
                b.instances.end = slot + 1;
            }
            _ => batches.push(Batch {
                mesh: m.mesh,
                texture: m.texture,
                instances: slot..slot + 1,
            }),
        }
    }
}
