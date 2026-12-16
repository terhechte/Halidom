"""Generate the original score and cues using NumPy and FFmpeg."""
import numpy as np
import subprocess
sr = 32000
def render(name,seconds,notes):
    out=np.zeros(int(sr*seconds))
    for start,midi,level,length,voice in notes:
        t=np.arange(int(length*sr))/sr
        phase=2*np.pi*440*(2**((midi-69)/12))*t
        if voice=='strings':
            tone=(np.sin(phase+.09*np.sin(28*t))+.3*np.sin(phase*2.002)+.2*np.sin(phase*3.003))*np.sin(np.pi*t/length)**1.5
        elif voice=='pulse':
            tone=np.sin(phase*(1.9-t))*(1-t/length)**3
        else:
            tone=sum(np.sin(phase*ratio)*gain*np.exp(-d*t) for ratio,gain,d in [(1,1,1.8),(2,.4,4),(3.01,.22,6),(5.15,.095,9)])
            tone*=np.minimum(1,t*120)*np.minimum(1,(length-t)*5)
        np.add.at(out,(int(start*sr)+np.arange(len(t)))%len(out),level*tone)
    for d in [.137,.271,.417]:out+=np.roll(out,int(d*sr))*.18
    subprocess.run(['ffmpeg','-loglevel','error','-y','-f','f32le','-ar',str(sr),'-ac','1','-i','-','-c:a','libvorbis','-q:a','5','assets/'+name+'.ogg'],input=out.astype('<f4').tobytes(),check=True)
notes=[]
for bar,(bass,third,melody) in enumerate([(38,53,69),(34,50,65),(41,57,72),(36,52,67),(38,53,74),(31,46,70),(34,50,69),(33,49,64),(38,53,65),(41,57,69),(36,52,67),(43,58,74),(34,50,77),(36,52,76),(33,49,73),(38,53,74)]):
    at=bar*4
    notes.extend([(at-.4,bass,.054,5.6,'strings'),(at,third,.033,4.2,'strings'),(at+.55,melody,.058,3.8,'strings')])
    for beat,note in enumerate([bass+12,bass+19,third+12,melody,bass+19,third+12]):
        notes.append((at+beat*.5,note,.078,3.2,'pluck'))
render('bells',64,notes)
render('gift',2,[(0,74,.22,1.8,'pluck'),(.18,81,.16,1.7,'pluck')])
render('pulse',.6,[(0,42,.35,.55,'pulse'),(0,66,.11,.5,'pulse')])
