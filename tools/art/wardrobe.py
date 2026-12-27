"""Build the street wardrobe on top of the fitted Blender exports, in metres."""
import argparse
import copy
from io import BytesIO
from pathlib import Path

import numpy as np
from PIL import Image

from fit_cast import Model, OUT, TYPES, verify


class Tailor(Model):
    def put(self, data, kind="VEC3", component=5126):
        values = np.asarray(data, dtype=TYPES[component])
        buf = values.tobytes()
        views = self.doc['bufferViews']
        acc = self.doc['accessors']
        a = dict(componentType=component, count=len(values), type=kind, bufferView=len(views))
        if kind == "VEC3":
            a.update(min=values.min(0).tolist(), max=values.max(0).tolist())
        views.append(dict(buffer=0, byteOffset=len(self.buf)+len(self.appended), byteLength=len(buf)))
        self.appended += buf + bytes(-len(buf)%4)
        acc.append(a)
        return len(acc)-1

    def fabric(self, label, pattern):
        # A continuous repeat around the torso, mapped in cylindrical coordinates.
        v,u = np.mgrid[:512,:512]/512
        weave = .95 + .04*np.cos(u*480*np.pi)*np.cos(v*468*np.pi)
        if pattern=='kawung':
            x,y = (u*4)%1-.5,(v*4)%1-.5
            a,b = abs(x+y),abs(x-y)
            r = np.minimum(np.hypot((a-.49)/.41,b/.18),np.hypot((b-.49)/.41,a/.18))
            c = np.where(r<1,.97,.16)
            c[(r<.82)&(r>.62)] = .25
            c[r<.40] = .48
            c[(a*a+b*b)<.005] = .92
        elif pattern=='track':
            c = np.where((v>.60)&(v<.69) | (abs(v-.73)<.012),1.,.42)
        else:
            c = np.full_like(v,.80)
        pixels = np.clip(c*weave*255,0,255).astype('uint8')
        out = BytesIO()
        Image.fromarray(np.repeat(pixels[:,:,None],3,2)).save(out,format='PNG')
        raw = out.getvalue()
        d = self.doc
        d['images'].append(dict(name=label,bufferView=len(d['bufferViews']),mimeType='image/png'))
        d['bufferViews'].append(dict(buffer=0,byteOffset=len(self.buf)+len(self.appended),byteLength=len(raw)))
        self.appended += raw + bytes(-len(raw)%4)
        d['textures'].append(dict(source=len(d['images'])-1))
        return dict(index=len(d['textures'])-1)

    def add(self, name, mesh_name, attr, ids, color, rough=.72, metal=0.,texture=None):
        d = self.doc
        pbr = dict(baseColorFactor=[*color,1],metallicFactor=metal,roughnessFactor=rough)
        if texture is not None:
            pbr['baseColorTexture'] = texture
        part = dict(attributes=attr,indices=ids,material=len(d['materials']))
        d['materials'].append(dict(name=mesh_name,doubleSided=True,pbrMetallicRoughness=pbr))
        self.parts[name] = part
        next(n for n in self.nodes if n['name']=='HeroRig')['children'].append(len(self.nodes))
        self.nodes.append(dict(mesh=len(d['meshes']),name=name,skin=0))
        d['meshes'].append(dict(name=mesh_name,primitives=[part]))

    def variant(self,src,tag,label,pattern):
        part = self.parts[src]
        attr = part['attributes'].copy()
        indices = part['indices']
        p = self.part(src).copy()
        x,y,z = p.T
        color = np.ones_like(p)
        if tag.startswith('Top'):
            p += self.part(src,'NORMAL')*.005
            v = (y-y.min())/np.ptp(y)
            u = .5+np.arctan2(x,z-.026)/(2*np.pi)
            if pattern=='kawung':
                v = v*1.8
                u = u*2
                y -= .035*(1-v/1.8)**3
            else:
                x *= 1.004
                y -= .019*(1-v)**2
                color[(abs(x)<.005)&(z>.09)] = .17
            attr['TEXCOORD_0'] = self.put(np.stack([u,v],1),'VEC2')
            texture = self.fabric(label,pattern)
        else:
            src_mat = self.doc['materials'][part['material']]['pbrMetallicRoughness']
            texture = copy.deepcopy(src_mat.get('baseColorTexture'))
            if tag=='Bottom_3':
                # Trim the chino pattern just above the knees. Flatten the last
                # ring into a cuff while preserving thigh weights and UV seams.
                hem = self.part('Eyes_Main')[:,1].mean()*.347
                tris = self.arr(indices).reshape(-1,3)
                kept = tris[y[tris].max(axis=1)>hem+.009]
                indices = self.put(kept.reshape(-1,1),'SCALAR',5123)
                below = y<hem
                y[below]=hem
                t=np.clip((hem+.18-y)/.155,0,1)
                x+=(x-np.sign(x)*.123)*.10*t
                z+=(z-.015)*.14*t
                color[y<hem+.021] = .36
            elif tag=='Bottom_4':
                x *= 1-.075*np.clip((.60-y)/.34,0,1)
                color[y<.14] = .47
            else:
                x *= 1.004
                z += .014*np.clip(z/.18,0,1)
                color[y<y.min()+.042] = [.43,.31,.19]
                color[(y>y.min()+.048)&(y<y.min()+.061)] = .2
        attr['POSITION'] = self.put(p)
        attr['COLOR_0'] = self.put(color)
        self.add(tag,label,attr,indices,[1,1,1],texture=texture)

    def accessory(self,tag,profiles,base,rough=.62,metal=.0):
        # Sweep ellipse profiles; extra surfaces share one draw call per item.
        vertices,triangles,colors = [],[],[]
        segments = 48
        for profile,tint in profiles:
            start = len(vertices)
            for row,(x,y,z,w,d) in enumerate(profile):
                for i in range(segments):
                    a = (i/segments)*2*np.pi
                    vertices.append([x+w*np.sin(a),y,z+d*np.cos(a)])
                    colors.append(tint)
                    if row:
                        k = start+(row-1)*segments
                        a,b = k+i,k+(i+1)%segments
                        triangles += [[a,b,b+segments],[a,b+segments,a+segments]]
        p,t = np.array(vertices),np.array(triangles)
        a,b,c = p[t].transpose(1,0,2)
        n = np.zeros_like(p)
        for col in t.T:
            np.add.at(n,col,np.cross(b-a,c-a))
        n /= np.maximum(np.linalg.norm(n,axis=1,keepdims=True),1.e-12)
        n[np.linalg.norm(n,axis=1)<.5] = [0,1,0]
        attrs = dict(POSITION=self.put(p),NORMAL=self.put(n),COLOR_0=self.put(colors),
                     JOINTS_0=self.put(np.tile([self.joints.index('head'),0,0,0],(len(p),1)),'VEC4',5123),
                     WEIGHTS_0=self.put(np.tile([1,0,0,0],(len(p),1)),'VEC4'))
        self.add(tag,tag,attrs,self.put(t.reshape(-1,1),'SCALAR',5123),base,rough,metal)

    def accessories(self):
        _,y,z = self.part('Eyes_Main').mean(0)
        cy = y+.046
        cz = z-.094
        white,dark = [1.,1.,1.],[.22,.23,.26]
        def band(rows):
            return [(0,cy+h,cz+dz,w,d) for h,w,d,dz in rows]
        crown = band([(0,.094,.123,0),(.014,.096,.124,0),(.046,.089,.115,0),
                      (.068,.072,.096,0),(.084,.044,.060,0),(.09,.001,.001,0)])
        visor = band([(-.009,.001,.001,.116),(-.009,.091,.079,.116),
                      (-.003,.092,.079,.116),(.001,.001,.001,.116)])
        trim = band([(.002,.096,.125,0),(.011,.097,.126,0)])
        self.accessory('Hat_1',[(crown,white),(visor,white),(trim,dark)],[.04,.09,.16])
        brim = band([(-.027,.153,.174,0),(-.020,.154,.175,0),(.009,.101,.127,0),
                     (.075,.086,.11,0),(.083,.079,.102,0),(.087,.001,.001,0)])
        self.accessory('Hat_2',[(brim,white),(band([(.012,.102,.128,0),(.032,.098,.123,0)]),dark)],
                       [.42,.32,.18])
        peci = band([(-.005,.092,.115,0),(.006,.094,.118,0),(.092,.083,.108,0),
                     (.096,.079,.107,0),(.096,.001,.001,0)])
        self.accessory('Hat_3',[(peci,white),(band([(.010,.095,.119,0),(.014,.095,.119,0)]),[2.5,2.,1.])],
                       [.019,.018,.021])
        loops = []
        shades = []
        for sign in (-1,1):
            loops.append(([(sign*.077,y-.044+h,.049,w,w) for h,w in
                           [(-.011,.001),(-.006,.005),(0,.006),(.006,.005),(.011,.001)]],white))
            shades.append(([(sign*.034,y-.004+h,z+.022,w,.005) for h,w in
                            [(-.022,.012),(-.019,.023),(-.010,.029),(.012,.031),(.016,.027)]],white))
            shades.append(([(sign*.066,y+h,z-.036,.002,.058) for h in [.004,.009]],dark))
        shades.append(([(0,y+h,z+.022,.014,.003) for h in [.002,.008]],dark))
        self.accessory('Ear_1',loops,[.92,.56,.12],.28,.68)
        self.accessory('Shades',shades,[.035,.044,.056],.22,.18)

    def target(self,name,label,delta):
        mesh = self.doc['meshes'][next(n['mesh'] for n in self.nodes if n['name']==name)]
        part = self.parts[name]
        keys = mesh.setdefault('extras',{}).setdefault('targetNames',[])
        index = keys.index('Blink') if 'Blink' in keys else len(keys)
        part.setdefault('targets',[]).insert(index,dict(POSITION=self.put(delta)))
        mesh.setdefault('weights',[]).insert(index,0.)
        keys.insert(index,label)

    def comb(self):
        eyes = self.part('Eyes_Main').mean(0)
        for i in range(5):
            p = self.part('Hair_'+str(i))
            x,y,z = (p-eyes).T
            # Lift a swept fringe away from both pupils. Let long locks fall
            # to either side of the cheek, keeping the temples covered.
            front = np.clip((z+.05)/.048,0,1)
            width = np.clip((.088-abs(x))/.036,0,1)
            if (y.min()>-.16 and z.max()>.037):
                p[:,1] += np.clip(.068-y,0,None)*.84*width*front
                p[:,2] -= np.clip(z-.012,0,None)*.48*width*front
            else:
                p[:,0] += np.sign(x)*np.clip(.076-abs(x),0,None)*front*np.clip((.039-y)/.038,0,1)
        # A fitted cut under hats shares its hair material with the source.
        src = 'Hair_4' if eyes[1]>1.5 else 'Hair_2'
        node = next(n for n in self.nodes if n.get('name')==src)
        mesh = copy.deepcopy(self.doc['meshes'][node['mesh']])
        m = mesh['primitives'][0]
        p = self.part(src).copy()
        x,y,z = (p-eyes).T
        u = np.clip((y-.018)/.056,0,1)
        p[:,0] *= 1-u*.15
        p[:,1] -= np.clip(y-.057,0,None)*.56
        p[:,2] -= (z+.09)*u*.18
        m['attributes']['POSITION'] = self.put(p)
        self.parts['Hair_6'] = m
        next(n for n in self.nodes if n['name']=='HeroRig')['children'].append(len(self.nodes))
        self.nodes.append(dict(mesh=len(self.doc['meshes']),name='Hair_6',skin=node['skin']))
        self.doc['meshes'].append(mesh)

    def build(self):
        self.comb()
        skin = self.doc['materials'][self.parts['HeroBody']['material']]
        if 'normalTexture' in skin:
            # Keep pores subtle when the face occupies most of the screen.
            skin['normalTexture']['scale'] = .38
        # Close the neckline around the lower neck and soften the shoulder line.
        for slot in ('Top_0','Top_1','Top_2'):
            p = self.part(slot)
            x,y,z = p.T
            collar = np.clip((y-y.max()+.072)/.062,0,1)*np.clip((.155-abs(x))/.066,0,1)
            x *= 1-.15*collar
            z += (.044-z)*.13*collar
            y -= .011*np.clip((abs(x)-.125)/.085,0,1)*np.clip((y-y.max()+.15)/.12,0,1)
        # Ease the outer sleeve towards the upper arm without pulling the
        # cuff into the skin. Keep full clearance for wrists and forearms.
        scale = self.part('Eyes_Main')[:,1].mean()/1.56
        for slot in ('Top_1','Top_2'):
            x,y,z = self.part(slot).T
            r = abs(x)/scale
            u = np.clip((r-.19)/.084,0,1)*np.clip((.41-r)/.085,0,1)
            line = (1.52-1.045*r)*scale
            y -= (y-line)*u*.16
            z -= (z-.018)*u*.14
        self.variant('Top_1','Top_3','shirt_kawung','kawung')
        self.variant('Top_2','Top_4','sweater_track','track')
        self.variant('Bottom_1','Bottom_3','pants_bermuda','bermuda')
        self.variant('Bottom_1','Bottom_4','pants_tapered','denim')
        self.variant('Shoes_0','Shoes_2','shoes_gum','gum')
        self.accessories()
        eyes = self.part('Eyes_Main').mean(0)
        for name in list(self.parts):
            if not name.startswith(('Top_', 'Bottom_','Bare','HeroBody')):
                continue
            if name.startswith('Bare'):
                # Compact the optional arm and leg sections before adding shape keys.
                part = self.parts[name]
                unique, remap = np.unique(self.arr(part['indices']),return_inverse=True)
                part['attributes'] = part['attributes'].copy()
                for k,i in part['attributes'].items():
                    acc = self.doc['accessors'][i]
                    part['attributes'][k] = self.put(self.arr(i)[unique],acc['type'],acc['componentType'])
                part['indices'] = self.put(remap.reshape(-1,1),'SCALAR',5123)
            p = self.part(name).copy()
            x,y,z = p.T
            u = y/eyes[1]
            shoulder = np.exp(-((u-.832)/.105)**2)*np.clip((.933-u)*24,0,1)
            waist = np.exp(-((u-.659)/.14)**2)*np.clip((.92-u)*14,0,1)
            torso = np.clip((.247-abs(x))/.055,0,1)
            zero = np.zeros_like(x)
            self.target(name,'frame',np.stack([np.clip(x,-.23,.23)*.128*shoulder,zero,(z-.02)*.19*shoulder*torso],1))
            self.target(name,'waist',np.stack([x*.22*waist*torso,zero,(z-.02)*.29*waist*torso],1))
        p = self.part('HeroBody').copy()
        x,y,z = (p-eyes).T
        front = np.clip((z+.04)*35,0,1)
        zero = np.zeros_like(x)
        def falloff(w,h,center):
            return np.exp(-((x/w)**2+((y-center)/h)**2))*front
        self.target('HeroBody','mouth_width',np.stack([.23*x*falloff(.038,.017,-.066),zero,zero],1))
        self.target('HeroBody','nose_tip',np.stack([zero,.006*falloff(.013,.013,-.03),.006*falloff(.014,.02,-.028)],1))
        self.target('HeroBody','chin_depth',np.stack([zero,zero,.012*falloff(.035,.022,-.096)],1))
        self.target('HeroBody','temple',np.stack([.14*x*falloff(.099,.045,.021),zero,zero],1))
        self.doc['asset']['extras']['wardrobe'] = 1


if __name__=='__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--source',type=Path,default=OUT)
    parser.add_argument('--verify',action='store_true')
    args = parser.parse_args()
    for gender in ('male','female'):
        file = 'hero_studio_'+gender+'.glb'
        if not args.verify:
            model = Tailor(args.source/('hero_creator_'+gender+'.glb'))
            assert model.doc['asset']['extras'].get('fitted') and 'BareLegs' in model.parts
            assert not model.doc['asset']['extras'].get('wardrobe')
            model.build()
            model.write(OUT/file)
        model = Tailor(OUT/file)
        verify(model)
        for name,part in model.parts.items():
            for t in part.get('targets',[]):
                assert model.doc['accessors'][t['POSITION']]['count']==len(model.part(name))
        assert len(model.parts['HeroBody']['targets'])==17
        print(file,len(model.parts),'parts OK')
