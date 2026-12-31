"""Reusable miniature studio for the Frontier Lab game art. Execute through render.py."""
import bpy
import bmesh
import math
import random
import os
from math import sin, cos, sqrt, pi, radians, atan2
from mathutils import Vector, Euler, Matrix
from pathlib import Path
from functools import lru_cache

OUTPUT = Path(os.environ.get("LAB_RENDER_DIR", "target/art"))
OUTPUT.mkdir(exist_ok=True, parents=True)
S = bpy.context.scene
CAM_HEIGHT = 24.5
D = radians
Z = Vector((0,0,1))
WHITE='fffaf2'
TEAL='129397'
BLUE='4589dd'
NAVY='1f314c'
DARK='111f34'
GOLD='ffb348'
APRICOT='ff7f53'
LEAF='52b798'
WOOD='c57951'
OAK='ffbd83'
PINE='c58658'
SILVER='a3b7c8'
BLACK='182439'
PAPER='f0fbff'
GREY='bac7d9'
BOOKS=[TEAL,GOLD,BLUE,APRICOT,'a7cbd6','e65749','ea9365','6382ad','f6d792','706ba1',NAVY]
POTS=['e77b4b','eadcc8','fef7ec','449ca7','faac43']
identity=Matrix.Identity(4)
stack=[identity]

def rgb(code):
    if not isinstance(code, str):
        return code
    c=[int(code[j:j+2],16)/255 for j in (0,2,4)]
    return tuple(x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4 for x in c)

@lru_cache(None)
def mat(code,rough=.52,metal=0,emit=0):
    if isinstance(code,bpy.types.Material):return code
    m=bpy.data.materials.new(str(code))
    m.use_nodes=True
    p=m.node_tree.nodes.get("Principled BSDF")
    p.inputs['Base Color'].default_value=(*rgb(code),1)
    p.inputs['Roughness'].default_value=rough
    p.inputs['Metallic'].default_value=metal
    if emit:
        p.inputs['Emission Color'].default_value=(*rgb(code),1)
        p.inputs['Emission Strength'].default_value=emit
    return m

class group:
    def __init__(self,at=(0,0,0),rz=0,rx=0,ry=0,scale=1):
        self.trans=Matrix.Translation(at)@Euler((D(rx),D(ry),D(rz)),'XYZ').to_matrix().to_4x4()@Matrix.Scale(scale,4)
    def __enter__(self):
        stack.append(stack[-1]@self.trans)
    def __exit__(self,*args):
        stack.pop()

def register(me,at,col,rot=(0,0,0),name='Prop',smooth=True):
    o=bpy.data.objects.new(name,me)
    S.collection.objects.link(o)
    r=rot.to_matrix().to_4x4() if hasattr(rot,'to_matrix') else Euler(tuple(map(D,rot))).to_matrix().to_4x4()
    o.matrix_world=stack[-1]@Matrix.Translation(at)@r
    if col is not None:o.data.materials.append(mat(col))
    if smooth and hasattr(me,'polygons'):me.polygons.foreach_set('use_smooth',[True]*len(me.polygons))
    return o

def bevel(o,radius,segs=3):
    if radius>0:
        m=o.modifiers.new('Roundovers','BEVEL')
        m.width=radius
        m.segments=segs
        m.harden_normals=True
        m.use_clamp_overlap=True
        n=o.modifiers.new('Normals','WEIGHTED_NORMAL')
        n.keep_sharp=True
    return o

def mesh(v,f,at,col,rot=(0,0,0),smooth=False):
    me=bpy.data.meshes.new('Shape')
    me.from_pydata(v,[],f)
    me.update()
    return register(me,at,col,rot,smooth=smooth)

def box(at,dims,col,r=.012,rot=(0,0,0),segs=3):
    x,y,z=[d*.5 for d in dims]
    v=[(a*x,b*y,c*z)for c in (-1,1)for b in (-1,1)for a in (-1,1)]
    f=[(0,2,3,1),(4,5,7,6),(0,1,5,4),(2,6,7,3),(0,4,6,2),(1,3,7,5)]
    return bevel(mesh(v,f,at,col,rot),min(r,min(dims)*.49),segs)

def lathe(at,profile,col,rot=(0,0,0),n=32,smooth=True):
    v=[(r*cos(i*2*pi/n),r*sin(i*2*pi/n),h)for h,r in profile for i in range(n)]
    f=[(a*n+i,a*n+(i+1)%n,(a+1)*n+(i+1)%n,(a+1)*n+i)for a in range(len(profile)-1)for i in range(n)]
    f.extend([tuple(reversed(range(n))),tuple(range(len(v)-n,len(v)))])
    return mesh(v,f,at,col,rot,smooth)

def cyl(at,r,h,col,bevel_r=.008,rot=(0,0,0),r2=None,n=28):
    return bevel(lathe(at,[(-h/2,r),(h/2,r if r2 is None else r2)],col,rot,n),min(bevel_r,h*.45,r*.6),3)

def ball(at,radii,col,rot=(0,0,0),n=24):
    if isinstance(radii,(int,float)):radii=(radii,)*3
    me=bpy.data.meshes.new('Ellipse')
    bm=bmesh.new()
    bmesh.ops.create_uvsphere(bm,u_segments=n,v_segments=max(10,n//2+1),radius=1.0)
    bmesh.ops.scale(bm,vec=radii,verts=list(bm.verts))
    bm.to_mesh(me)
    bm.free()
    return register(me,at,col,rot)

def pipe(a,b,r,col,r2=None,n=16,bevel_r=.005):
    a,b=Vector(a),Vector(b)
    return cyl((a+b)/2,r,(b-a).length,col,bevel_r,(b-a).to_track_quat('Z','Y'),r2,n)

def thread(pts,r,col,smooth=True,cyclic=False):
    data=bpy.data.curves.new("Tube",'CURVE')
    data.dimensions='3D'
    data.resolution_u=12
    data.bevel_depth=r
    data.bevel_resolution=3
    data.use_fill_caps=True
    path=data.splines.new('BEZIER' if smooth else 'POLY')
    bits=path.bezier_points if smooth else path.points
    bits.add(len(pts)-1)
    for p,pt in zip(bits,pts):
        if smooth:
            p.co=pt;p.handle_left_type='AUTO';p.handle_right_type='AUTO'
        else:p.co=(*pt,1)
    path.use_cyclic_u=cyclic
    return register(data,(0,0,0),col)

def ring(at,r,t,col,rot=(0,0,0)):
    with group(at,rot[2],rot[0],rot[1]):
        return thread([(r*cos(i*pi/6),r*sin(i*pi/6),0)for i in range(12)],t,col,True,True)

def text(at,body,size,col,rot=(90,0,0),extrude=.004):
    data=bpy.data.curves.new('Type','FONT')
    data.body=body
    data.align_x='CENTER';data.align_y='CENTER'
    data.size=size
    data.extrude=extrude
    data.bevel_depth=extrude/2
    data.resolution_u=8
    return register(data,at,col,rot)

def lamp(kind,at,focus,watts,color='ffffff',size=3.):
    l=bpy.data.lights.new(kind,kind)
    l.energy=watts
    if kind=='AREA':l.shape='DISK';l.size=size
    if kind=='SUN':l.angle=D(size)
    if kind=='POINT':l.shadow_soft_size=size
    l.color=rgb(color)
    return register(l,at,None,(Vector(focus)-Vector(at)).to_track_quat('-Z','Y'))

def shadow_ground(size=40):
    g=box((0,0,-.04),(size,size,.08),'d7bd98',0)
    g.is_shadow_catcher=True
    return g

def lighting(power=1,city=False):
    world=S.world
    world.use_nodes=True
    bg=world.node_tree.nodes.get('Background')
    bg.inputs[0].default_value=(*rgb('deecff'),1)
    bg.inputs[1].default_value=.75*power
    # Morning sun from the large windows and two studio softboxes.
    lamp('SUN',(-12,1.8,5.6),(0,0,0),2.65*power,'ffdea7',5 if not city else 14)
    lamp('AREA',(-2,-3,8),(0,0,.7),650*power,'fff5e3',7)
    lamp('AREA',(5,-3,5),(0,0,.9),390*power,'cfebff',6)
    lamp('AREA',(0,6,5),(0,0,.9),300*power,'ffeabb',5)

def reset(seed=35):
    for obj in list(S.objects):bpy.data.objects.remove(obj,do_unlink=True)
    for arr in (bpy.data.meshes,bpy.data.curves,bpy.data.cameras,bpy.data.lights):
        for item in list(arr):
            if not item.users:arr.remove(item)
    random.seed(seed)
    S.render.engine='CYCLES'
    S.cycles.device='CPU'
    S.cycles.samples=int(os.getenv('LAB_SAMPLES','20'))
    S.cycles.use_denoising=True
    S.cycles.max_bounces=5
    S.cycles.diffuse_bounces=3
    S.cycles.glossy_bounces=2
    S.cycles.sample_clamp_indirect=6
    S.cycles.use_adaptive_sampling=True
    S.view_settings.view_transform='Khronos PBR Neutral'
    S.view_settings.exposure=-.1
    S.render.resolution_percentage=int(os.environ.get('LAB_RES','100'))
    S.render.image_settings.file_format='PNG'
    S.render.image_settings.color_mode='RGBA'
    S.render.image_settings.color_depth='8'
    S.render.film_transparent=True
    S.render.dither_intensity=0.4

def camera(size,ppm,center=(0,0,0),height=CAM_HEIGHT,azimuth=45):
    w,h=size
    S.render.resolution_x=w;S.render.resolution_y=h
    c=bpy.data.cameras.new("Cutaway")
    c.type='ORTHO'
    c.ortho_scale=max(w,h)/ppm
    cam_dir=Vector((cos(D(height))*sin(D(azimuth)),-cos(D(height))*cos(D(azimuth)),sin(D(height))))
    o=register(c,Vector(center)+cam_dir*40,None,(-cam_dir).to_track_quat('-Z','Y'))
    S.camera=o
    return o

def render(name):
    S.render.filepath=str(OUTPUT/f"{name}.png")
    print(f"Drawing {name} with {len(S.objects)} parts",flush=True)
    bpy.ops.render.render(write_still=True)


def render_set(prefix, models, setup):
    """Render numbered miniatures, packing each finished PNG unless previewing."""
    from argparse import ArgumentParser
    import sys
    from pack import pack

    parser = ArgumentParser(description=f"Bake {prefix} miniatures.")
    parser.add_argument("ids", type=int, nargs="*", help="model IDs, default all")
    parser.add_argument("--preview", action="store_true", help="skip packing game assets")
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
    valid = range(len(models))
    if any(i not in valid for i in args.ids):
        parser.error(f"expected {prefix} IDs from 0 to {len(models) - 1}")
    for i in args.ids or valid:
        reset()
        setup()
        models[i]()
        name = f"{prefix}{i}"
        render(name)
        if not args.preview:
            pack([OUTPUT / f"{name}.png"], Path(__file__).resolve().parents[2] / "assets/lab")
