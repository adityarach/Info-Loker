"""Split the lower garment from patterned suit meshes after fit_cast.py."""
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

from fit_cast import Model, OUT, verify

# Linear RGB for dark denim, stone grey and indigo fabrics.
COLOURS = {
    "man_flanel": [.038, .064, .102],
    "bapak_peci": [.084, .075, .064],
    "man_ojol": [.036, .043, .052],
    "woman_batik": [.082, .047, .044],
}


def split(model, colour):
    part = model.parts["Suit_Main"]
    # Weld UV seams only for component detection. The original UVs, normals,
    # vertex weights, and the order of every retained triangle stay unchanged.
    p, rev = np.unique(model.part("Suit_Main").round(4), axis=0, return_inverse=True)
    tris = model.arr(part["indices"]).reshape(-1, 3)
    a, b, c = rev.ravel()[tris].T
    edges = coo_matrix((np.ones(3*len(a)), (np.r_[a,b,c],np.r_[b,c,a])),
                       shape=(len(p),len(p)))
    _, labels = connected_components(edges, directed=False)
    lower = labels[a] == labels[p[:, 1].argmin()]
    assert lower.any() and (~lower).any()
    assert p[np.unique(a[lower]), 1].max() < 1.12
    d = model.doc
    source = next(node for node in model.nodes if node.get("name") == "Suit_Main")
    mesh = d["meshes"][source["mesh"]]
    idx = len(d["accessors"])
    d["accessors"].append(d["accessors"][part["indices"]].copy())
    model.replace(idx, tris[lower].reshape(-1, 1))
    model.replace(part["indices"], tris[~lower].reshape(-1, 1))
    mesh["primitives"].append(dict(attributes=part["attributes"], indices=idx,
                                   material=len(d["materials"])))
    d["materials"].append(dict(name="Twill", doubleSided=True,
        pbrMetallicRoughness=dict(baseColorFactor=[*colour, 1], roughnessFactor=.83,
                                  metallicFactor=0.)))
    d["asset"]["extras"]["separate_fabrics"] = 1


if __name__ == "__main__":
    for name, rgb in COLOURS.items():
        file = OUT / ("npc_" + name + ".glb")
        model = Model(file)
        if not model.doc["asset"]["extras"].get("separate_fabrics"):
            split(model, rgb)
            verify(model)
            model.write(file)
        model = Model(file)
        verify(model)
        node = next(n for n in model.nodes if n.get("name") == "Suit_Main")
        prims = model.doc["meshes"][node["mesh"]]["primitives"]
        assert len(prims) == 2 and all(model.arr(p["indices"]).max() < len(model.part("Suit_Main")) for p in prims)
        print(name, "OK")
