#!/usr/bin/env python3
"""Generate the tested direct GPIO carrier board using KiCad's pcbnew API.
Requires KiCad 10 and its Python bindings. No original PCB is modified.
"""
from pathlib import Path
import os
import pcbnew as p

BASE=Path(__file__).resolve().parent
NAME="AtomicBeacon_Minimal"
LIB=Path(os.environ.get("KICAD_FOOTPRINT_DIR","/usr/share/kicad/footprints"))
b=p.BOARD()
b.SetCopperLayerCount(2)
b.GetDesignSettings().SetAuxOrigin(p.VECTOR2I(p.FromMM(0),p.FromMM(30)))
b.GetDesignSettings().SetBoardThickness(p.FromMM(1.6))
v=lambda x,y:p.VECTOR2I(p.FromMM(x),p.FromMM(y))
def net(name):
    n=p.NETINFO_ITEM(b,name);b.Add(n);return n
gpio=net("GPIO1");drive=net("DRIVE");gnd=net("GND")
def fp(lib,name,ref,value,x,y):
    folder=BASE/(lib+".pretty") if lib=="AtomicBeacon_Minimal" else LIB/(lib+".pretty")
    f=p.FootprintLoad(str(folder),name)
    if f is None:raise RuntimeError(f"Missing footprint {lib}:{name}")
    f.SetFPIDAsString(f"{lib}:{name}")
    f.SetReference(ref);f.SetValue(value)
    f.SetPosition(v(x,y));b.Add(f)
    f.Value().SetVisible(False)
    return f
def pad(f,n):return next(q for q in f.Pads() if q.GetNumber()==str(n))
def assign(f,n,net):pad(f,n).SetNet(net)
# Module from original SuperMini carrier: 15.24mm row spacing, USB toward top.
j1=fp("Connector_PinSocket_2.54mm","PinSocket_1x08_P2.54mm_Vertical","J1","ESP32_LEFT",4.5,5)
j2=fp("Connector_PinSocket_2.54mm","PinSocket_1x08_P2.54mm_Vertical","J2","ESP32_RIGHT",19.74,5)
assign(j2,7,gpio);assign(j2,2,gnd)
for f in (j1,j2):
    for q in f.Pads():
        num=q.GetNumber()
        if f.GetReference()=="J2" and num in ("2","7"): continue
        assign(f,num,net(f"unconnected-({f.GetReference()}-Pin_{num}-Pad{num})"))
r=fp("Resistor_THT","R_Axial_DIN0207_L6.3mm_D2.5mm_P10.16mm_Horizontal","R1","220R",26,7)
assign(r,1,gpio);assign(r,2,drive)
l=fp("AtomicBeacon_Minimal","L_Radial_D16mm_P12mm","L1","3.5mH",34.5,19)
assign(l,1,drive);assign(l,2,gnd)
h1=fp("MountingHole","MountingHole_2.2mm_M2","H1","M2",25,27.5)
h2=fp("MountingHole","MountingHole_2.2mm_M2","H2","M2",42.5,2.5)
for h in (h1,h2):
    h.SetAttributes(h.GetAttributes()|p.FP_EXCLUDE_FROM_BOM|p.FP_EXCLUDE_FROM_POS_FILES|p.FP_BOARD_ONLY)
    h.Reference().SetVisible(False)
# Board edges
for a,z in [((0,0),(45,0)),((45,0),(45,30)),((45,30),(0,30)),((0,30),(0,0))]:
    s=p.PCB_SHAPE();s.SetShape(p.SHAPE_T_SEGMENT);s.SetStart(v(*a));s.SetEnd(v(*z));s.SetLayer(p.Edge_Cuts);s.SetWidth(p.FromMM(.05));b.Add(s)
def route(n,layer,points,width=.5):
    for a,z in zip(points,points[1:]):
        tr=p.PCB_TRACK(b);tr.SetStart(v(*a));tr.SetEnd(v(*z));tr.SetWidth(p.FromMM(width));tr.SetLayer(layer);tr.SetNet(n);b.Add(tr)
route(gpio,p.F_Cu,[(19.74,20.24),(22.8,20.24),(23.8,19.24),(23.8,9.2),(26,7)])
route(drive,p.F_Cu,[(36.16,7),(36.16,9.2),(35.1,10.26),(29.5,10.26),(28.5,11.26),(28.5,19)])
route(gnd,p.B_Cu,[(19.74,7.54),(21.2,7.54),(22.3,6.44),(22.3,4),(23.3,3),(39,3),(40,4),(40,5),(42,7),(42,17.5),(40.5,19)])
# Silkscreen. No copper under ESP32 antenna region.
def label(t,x,y,size=.85,thick=.13):
    xtext=p.PCB_TEXT(b);xtext.SetText(t);xtext.SetPosition(v(x,y));xtext.SetTextSize(v(size,size));xtext.SetTextThickness(p.FromMM(thick));xtext.SetLayer(p.F_SilkS);b.Add(xtext)
def ref(f,x,y):
    f.Reference().SetPosition(v(x,y));f.Reference().SetTextSize(v(.85,.85));f.Reference().SetTextThickness(p.FromMM(.13))
ref(j1,4.5,2.7);ref(j2,19.74,2.7);ref(r,31.08,4.9);ref(l,34.5,9.3)
label("USB UP",12.12,2.7,.9)
label("ESP32-C3",12.12,12,.95)
label("SUPERMini",12.12,13.6,.9)
label("GPIO1",16.4,20.24,.8)
label("GND",16.7,7.54,.8)
label("220R",31.08,7,.85)
label("3.5mH",34.5,19,1)
label("MINIMAL v1.0",36,28.7,.85)
label("ANTENNA",12.12,25.3,.85)
p.SaveBoard(str(BASE/(NAME+".kicad_pcb")),b)
