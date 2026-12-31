"""Run using blender -b --factory-startup -t 10 --python-exit-code 1 -P tools/art/render.py -- room0"""
import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parent))
from studio import *

for job in sys.argv[sys.argv.index('--')+1:]:
    reset()
    if job.startswith('roomData'):
        from datacenter import equipment_room
        equipment_room(int(job[-1]),job.startswith('roomDataDusk'))
    elif job.startswith('gpuCard'):
        from datacenter import board
        board(int(job[-1]))
    elif job.startswith('room'):
        from room import interior
        interior(int(job[-1]),job.startswith('roomDusk'))
    elif job.startswith('desk'):
        from people import workstation
        from pack import split_desk
        workstation(*split_desk(job))
    elif job.startswith('gpu'):
        from hardware import server
        server(int(job[3]), int(job[4:]) if len(job)>4 else 1)
    elif job.startswith('portrait'):
        from people import portrait
        portrait(int(job[8:]))
    elif job.startswith('add'):
        from furniture import fitout
        fitout(int(job[-1]))
    elif job.startswith('icon'):
        from symbols import icon
        icon(int(job[4:]))
    elif job.startswith('city'):
        from city import skyline
        skyline(job=='cityDusk')
    else:raise ValueError(job)
    render(job)
