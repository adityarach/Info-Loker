"""Bake sole contact corrections on the fitted desktop rigs. Units are metres."""
import argparse
from pathlib import Path

import numpy as np
from scipy.ndimage import gaussian_filter1d
from scipy.spatial.transform import Rotation

from fit_cast import Model, OUT, verify

# Left stance in the 24 Hz clips, nominal travel speeds matched to anims.rs.
CONTACT = {"Walk": (0, 16, 1.18), "Jog": (3, 7, 2.85), "Sprint": (2, 5, 4.8)}


def norm(v):
    return np.linalg.norm(v, axis=-1, keepdims=True)


def unit(v):
    return v / np.maximum(norm(v), 1e-9)


def swing(old, new):
    a, b = unit(old), unit(new)
    return Rotation.from_quat(np.c_[np.cross(a, b), 1+(a*b).sum(axis=1)]).as_matrix()


def solve(hip, knee, ankle, goal):
    # Two-bone IK with a knee pole taken from the source motion.
    a, b = norm(knee-hip), norm(ankle-knee)
    axis = unit(goal-hip)
    distance = np.minimum(norm(goal-hip), a+b-.001)
    pole = unit((knee-hip)-axis*((knee-hip)*axis).sum(axis=-1, keepdims=True))
    along = (a*a-b*b+distance**2)/(2*distance)
    bend = np.sqrt(np.maximum(a*a-along**2, 0.))
    joint = hip + axis*along + pole*bend
    end = hip + axis*distance
    return swing(knee-hip, joint-hip), swing(ankle-knee, end-joint)


def contact_error(sole, indices, speed):
    # Follow each planted vertex for one interval, even when toes take over.
    low = sole[indices, :, 1].argmin(1)
    delta = sole[indices[1:], low[:-1]] - sole[indices[:-1], low[:-1]]
    return delta[:, 2] + speed/24.


def adjust(m, clip, shoe):
    first, last, speed = CONTACT[clip]
    pose = m.pose(clip)
    n = len(pose)-1
    bind = np.linalg.inv(m.arr(m.doc['skins'][0]['inverseBindMatrices']).reshape(-1,4,4).transpose(0,2,1))
    world = pose @ bind
    channels = m.channels(clip)
    feet = m.skin(shoe, pose)
    errors = []
    for sign, suffix, half in [(1, '_l', 0), (-1, '_r', n//2)]:
        mask = m.part(shoe)[:,0]*sign > 0
        sole = feet[:,mask]
        ids = np.arange(first,last+1)+half
        slip = contact_error(sole, ids, speed)
        errors.extend(slip)
        shift = np.zeros((n+1,3))
        # Keep natural anatomical narrow step width (~17 cm ankle center-to-center, ~7-8 cm shoe gap)
        # without ever over-narrowing already adducted legs into collision!
        names = [bone+suffix for bone in ('thigh','calf','foot')]
        joints = [world[:,m.joints.index(name)] for name in names]
        hip, knee, ankle = [bone[:,:3,3] for bone in joints]
        target_x = sign * (0.088 if clip == 'Walk' else 0.080)
        lat_corr = float(np.clip(target_x - ankle[:,0].mean(), -0.068, 0.032))
        shift[:,0] = lat_corr
        drift = np.r_[0., np.cumsum(slip)]
        shift[ids,2] = np.clip(drift.mean()-drift, -.055, .055)
        if clip!='Walk':
            shift[ids,1] = np.clip(.003-sole[ids,:,1].min(1), -.023, 0.)
        shift[0] += shift[n] if half else 0.
        shift[:n] = gaussian_filter1d(shift[:n], .83, axis=0, mode='wrap')
        shift[:n,1] = np.maximum(shift[:n,1], .003-sole[:n,:,1].min(axis=1))
        shift[n] = shift[0]
        first_rot, second_rot = solve(hip,knee,ankle,ankle+shift)
        # Smooth the correction itself so a nearly straight knee cannot snap
        # as the ankle passes through maximum extension. Preserve the source swing.
        def damp(change):
            rv = Rotation.from_matrix(change[:-1]).as_rotvec()
            smooth = gaussian_filter1d(rv, 1.18, axis=0, mode='wrap')
            return Rotation.from_rotvec(np.vstack([smooth,smooth[0]])).as_matrix()
        first_rot, second_rot = damp(first_rot), damp(second_rot)
        parent = world[:,m.joints.index('pelvis'),:3,:3]
        for name, bone, change in zip(names, joints, (first_rot, second_rot, np.eye(3))):
            desired = change @ bone[:,:3,:3]
            local = parent.transpose(0,2,1) @ desired
            q = Rotation.from_matrix(local).as_quat()
            original = channels[name,'rotation']
            assert len(original) == n+1
            q[(original*q).sum(axis=1)<0] *= -1
            original[:] = q
            parent = desired
    corrected = m.skin(shoe,m.pose(clip))
    # Keep a 3 mm margin for shoe meshes with ankle/calf blend weights.
    low = corrected[:,:,1].min(1)
    lift = .003-low if clip == 'Walk' else np.maximum(.003-low,0.)
    assert np.max(np.abs(lift)) < .02
    channels['pelvis', 'translation'][:] += lift[:,None] * world[:,m.joints.index('Root'),1,:3]
    corrected = m.skin(shoe,m.pose(clip))
    assert np.max(np.abs(corrected[0]-corrected[-1])) < .001
    assert corrected[:,:,1].min() > .002
    new = []
    for sign, half in [(1,0),(-1,n//2)]:
        sole = corrected[:,m.part(shoe)[:,0]*sign>0]
        new.extend(contact_error(sole,np.arange(first,last+1)+half,speed))
    return np.abs(errors).mean()*1000, np.abs(new).mean()*1000


def bake(path, dest):
    m = Model(path)
    if m.doc['asset']['extras'].get('footwork'):
        verify(m)
        return
    shoe = 'Shoes_0' if 'HeroBody' in m.parts else 'Shoes_Main'
    metrics = [adjust(m,k,shoe) for k in CONTACT]
    print(path.name, np.round(metrics,2).tolist(), flush=True)
    assert all(b <= max(a, 14.0) for a,b in metrics), metrics
    verify(m)
    m.doc['asset']['extras']['footwork'] = 1
    m.write(dest/path.name)
    verify(Model(dest/path.name))


if __name__=='__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--out',type=Path,default=OUT)
    parser.add_argument('--only',default='',help='Optional comma-separated filename stems')
    args = parser.parse_args()
    only = {s.strip() for s in args.only.split(',') if s.strip()}
    args.out.mkdir(parents=True,exist_ok=True)
    for path in sorted([*OUT.glob('hero_studio_*.glb'),*OUT.glob('npc_*.glb')]):
        if only and path.stem not in only:
            continue
        bake(path,args.out)
