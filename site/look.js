// Everything about how it looks: light, haze, ground, leaves, grass, water, sky, and the darkroom work at the end.
const { Vector2, Vector3, Vector4, Color, Matrix4 } = THREE;
const V = (x = 0, y = 0, z = 0) => ({ value: new Vector3(x, y, z) }), F = x => ({ value: x }), K = () => ({ value: new Color() });
const U = { // shared by every material
  uTime: F(0), uSun: V(0, 1, 0), uLamp: V(0, 1, 0), uLit: K(), uSunC: K(), uSkyZ: K(), uSkyH: K(), uAmbU: K(), uAmbD: K(), uNight: F(0), uDay: F(1),
  uFog: F(1 / 4200), uMist: F(0), uMistY: F(0), uCover: F(.35), uRain: F(0), uWet: F(0), uFrost: F(0), uWind: { value: new Vector2(1, 0) }, uGust: F(.4), uDrift: { value: new Vector2() }, uFlash: F(0), uTexel: F(1 / 2048), uSoft: F(1), // of the shadow maps: one of their pixels, and how many to blur over
  /* where the fog over what has not come begins and where it is full, in metres, and how much of it there is before the sky: see veil.js */ uVeil: V(), uMe: V(), /* 1 when they are under a roof, where no grass comes up through the floor */ uRoofed: F(0), /* the ground's textures repeat from uOrg mod 3072, so every repeat in metres must divide 3072 */ uOrg: { value: new Vector2() }, uTex: F(null), uLeaf: F(null), uPatchA: F(null), uPatchB: F(null), uPatch: { value: new Vector4(0, 0, 2, 96) },
  uMoon: V(0, 1, 0), uWater: K(), uPrev: F(null), uPrevD: F(null), uView: { value: new Matrix4() }, uProj: { value: new Matrix4() }, uIProj: { value: new Matrix4() }, uBow: F(0), uRing: { value: new Vector4(0, 0, -1, 0) },
  uTurf: K(), uDry: K(), uLp: { value: Array.from({ length: 6 }, () => new Vector4(0, -999, 0, 0)) }, uLc: { value: Array.from({ length: 6 }, () => new Color(1, .6, .3)) },
};
const NOISE = /* glsl */`float h21(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);} float vn(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h21(i),h21(i+vec2(1,0)),f.x),mix(h21(i+vec2(0,1)),h21(i+1.),f.x),f.y);} float fb(vec2 p){float a=.5,s=0.;for(int i=0;i<5;i++){s+=a*vn(p);p=mat2(1.6,1.2,-1.2,1.6)*p+17.;a*=.5;}return s;}`;
const AIR = /* glsl */`
uniform float uTime,uNight,uDay,uFog,uMist,uMistY,uCover,uRain,uWet,uFrost,uGust,uFlash; uniform vec3 uSun,uLamp,uLit,uSunC,uSkyZ,uSkyH,uAmbU,uAmbD; uniform vec2 uWind,uDrift,uOrg; uniform vec3 uVeil; uniform highp sampler2DArray uTex;
/* the colour of a great deal of air in a direction */
vec3 haze(vec3 d){ float s=max(dot(d,uSun),0.); float up=max(d.y,0.); float t=1.-exp(-up*4.2); vec3 c=mix(uSkyH,uSkyZ,t); float low=1.-smoothstep(0.,.55,up);
  c+=uSunC*(pow(s,5.)*.11*low+pow(s,28.)*.16+pow(s,220.)*.3)*(1.-uCover*.75); return c+uFlash*vec3(.5,.55,.7)*(1.-.6*up); }
vec3 low(vec3 d){ return haze(vec3(d.x,max(d.y,0.)*.35+.012,d.z)); }
/* the same where nothing has come yet: what is drawn and the sky behind it must agree */
vec3 veiled(vec3 d){ return mix(haze(d),low(d),smoothstep(.75,.3,d.y)); }
/* what lies white on whatever faces up */
vec3 frosted(vec3 c,float k){ return mix(c,vec3(.8,.85,.9),uFrost*k); }
float clouds(vec2 p){ vec2 q=(p+uOrg-uDrift)/2700.; float n=textureLod(uTex,vec3(q,4.),2.).b*.62+textureLod(uTex,vec3(q*3.1+.37,4.),1.).b*.38; return smoothstep(.62-uCover*.32,.75-uCover*.2,n); }
vec3 through(vec3 c,vec3 w){ vec3 v=w-cameraPosition; float l=length(v); vec3 d=v/max(l,.001);
  float hy=max(0.,(cameraPosition.y+w.y)*.5); float k=l*uFog*(1.+uRain*2.6)*exp(-hy/900.); vec3 e=exp(-k*vec3(.8,1.,1.32)-k*k*.35); vec3 hz=low(d); c=c*e+hz*(1.-e);
  if(uMist>.003){ float H=16.; float a=(cameraPosition.y-uMistY)/H,b=(w.y-uMistY)/H; float q=abs(a-b)<.01?exp(-max(a,-1.)):(exp(-max(b,-1.))-exp(-max(a,-1.)))/(a-b); float m=1.-exp(-uMist*l*.011*clamp(q,0.,3.)); c=mix(c,uSkyH*.72+uSunC*(.1+.22*pow(max(dot(d,uSun),0.),6.)),m); }
  if(uVeil.y>0.&&uVeil.z>0.) c=mix(c,veiled(d),smoothstep(uVeil.x,uVeil.y,l));
  return c; }
`;
const LIT = /* glsl */`
varying vec3 vW; uniform vec4 uRing,uLp[6]; uniform vec3 uLc[6]; uniform float uTexel; uniform int uSoft;
#if defined(USE_SHADOWMAP) && NUM_DIR_LIGHT_SHADOWS > 2
float tap(sampler2D m,vec3 c){ float s=0.; for(int i=-uSoft;i<=uSoft;i++) for(int j=-uSoft;j<=uSoft;j++) s+=step(c.z,unpackRGBAToDepth(texture2D(m,c.xy+vec2(i,j)*uTexel))); float w=float(2*uSoft+1); return s/(w*w); }
float inside(vec3 c){ vec2 a=abs(c.xy-.5); return step(max(a.x,a.y),.485)*step(c.z,1.); }
float sunlight(){ vec3 a=vDirectionalShadowCoord[0].xyz; if(inside(a)>0.) return tap(directionalShadowMap[0],a-vec3(0.,0.,.0007)); vec3 b=vDirectionalShadowCoord[1].xyz; if(inside(b)>0.) return tap(directionalShadowMap[1],b-vec3(0.,0.,.0011)); vec3 c=vDirectionalShadowCoord[2].xyz; if(inside(c)>0.) return mix(1.,tap(directionalShadowMap[2],c-vec3(0.,0.,.0022)),smoothstep(.485,.4,max(abs(c.x-.5),abs(c.y-.5)))); return 1.; }
#else
float sunlight(){ return 1.; }
#endif
/* sun, sky and bounce; thin things let light through; wet things shine */
float inCave=0.; /* how far from daylight, in a cave: no sun comes there, and eyes make out what is close */
vec3 lit(vec3 alb,vec3 n,float ao,float thin,float gloss){ vec3 v=normalize(cameraPosition-vW); float s=sunlight()*(1.-inCave)*(1.-clouds(vW.xz+uLamp.xz/max(uLamp.y,.2)*500.)*.8*(1.-uNight)); float nl=dot(n,uLamp); if(thin>0.) nl=nl>-.4?(nl+.4)/1.4:nl;
  vec3 sun=uLit*s; vec3 amb=mix(uAmbD,uAmbU,n.y*.5+.5)+uFlash*vec3(.8,.9,1.2)*max(n.y*.5+.5,0.); vec3 c=alb*(sun*max(nl,0.)+amb*ao); if(inCave>0.) c+=alb*inCave*vec3(.42,.39,.34)*(.12+.88*max(dot(n,v),0.))*(.05+.95*exp(-distance(cameraPosition,vW)*.19));
  if(thin>0.) c+=alb*sun*thin*(max(-nl,0.)*.55+.18+1.3*pow(max(dot(-v,uLamp),0.),5.));
  if(gloss>.01){ vec3 h=normalize(v+uLamp); float nv=max(dot(v,n),.02),nh=max(dot(n,h),0.),a=mix(.55,.05,gloss),d=nh*nh*(a-1.)+1.; float f=.04+.6*pow(1.-nv,5.); float sp=a/(3.14*d*d)*.25/max(mix(nv,1.,.4)*mix(max(nl,.02),1.,.4),.05); c+=sun*max(nl,0.)*min(sp,24.)*(.04+.5*pow(1.-max(dot(v,h),0.),5.))*3.*sqrt(gloss)+gloss*haze(reflect(-v,n))*f*.8*ao; }
  /* lamps and fires close by */
  for(int i=0;i<6;i++){ if(uLp[i].w<=0.) continue; vec3 l=uLp[i].xyz-vW; float q=dot(l,l),r=uLp[i].w; if(q<r*r){ float k=1.-q/(r*r); c+=alb*uLc[i]*k*k/(.35+q*.55)*(max(dot(n,l)*inversesqrt(q),0.)*.8+.2)*(.45+.55*ao); } }
  if(uRing.w>0.){ float d=distance(vW.xz,uRing.xy); c+=alb*uRing.w*smoothstep(uRing.z-9.,uRing.z,d)*smoothstep(uRing.z+1.,uRing.z,d); }
  return c; }
`;
/** A Lambert material with its lighting replaced by ours. `surf` must set alb, n, ao, thin, gloss and may set glow. */
function matter(key, { head = '', vert = '', fhead = '', surf, side = 0, u = {}, cover = false, flat = false }) {
  const m = new THREE.MeshLambertMaterial({ side, alphaToCoverage: cover });
  m.onBeforeCompile = s => {
    Object.assign(s.uniforms, U, u);
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 vW;' + head)
      .replace('#include <begin_vertex>', '#include <begin_vertex>\n' + vert)
      .replace('#include <fog_vertex>', `{vec4 q=vec4(transformed,1.);\n#ifdef USE_INSTANCING\nq=instanceMatrix*q;\n#endif\nvW=(modelMatrix*q).xyz;}`);
    s.fragmentShader = s.fragmentShader.replace('#include <shadowmap_pars_fragment>', '#include <shadowmap_pars_fragment>\n' + AIR + NOISE + LIT + fhead)
      .replace('#include <normal_fragment_begin>', '').replace('#include <normal_fragment_maps>', '').replace('#include <lights_lambert_fragment>', '').replace('#include <lights_fragment_begin>', '').replace('#include <lights_fragment_maps>', '').replace('#include <lights_fragment_end>', '')
      .replace('#include <opaque_fragment>', `vec3 alb=vec3(.5),n=vec3(0.,1.,0.),glow=vec3(0.); float ao=1.,thin=0.,gloss=0.,alpha=1.;\n${surf}\ngl_FragColor=vec4(max(through(lit(alb,n,ao,thin,gloss)+glow,vW),0.),alpha);`); rotten(s, key);
  };
  m.customProgramCacheKey = () => key;
  return m;
}

/* ---- Ground: colours from the generator, close detail from baked textures blended by height, stone projected from the side on cliffs ---- */
const TEX = /* glsl */`
/* a normal turned to whoever looks; and which way a flat piece of a thing lies, in the thing's own space */
vec3 facing(vec3 v){ vec3 n=normalize(v); return !gl_FrontFacing&&dot(n,vW-cameraPosition)>0.?-n:n; }
vec3 lying(vec3 o){ return abs(normalize(cross(dFdx(o),dFdy(o)))); }
vec4 tx(float l,vec2 p){ return texture(uTex,vec3(p,l)); }
void stone(float l,vec3 p,vec3 n,float sc,inout vec3 b,out vec4 t){ vec3 w=pow(abs(n),vec3(5.)); w/=w.x+w.y+w.z; vec4 X=tx(l,p.zy*sc),Y=tx(l,p.xz*sc),Z=tx(l,p.xy*sc); t=X*w.x+Y*w.y+Z*w.z; vec3 a=vec3(0.,X.y-.5,X.x-.5)*w.x+vec3(Y.x-.5,0.,Y.y-.5)*w.y+vec3(Z.x-.5,Z.y-.5,0.)*w.z; b+=a; }
`;
const M = {
  land: matter('land', {
    head: 'attribute vec4 aG,aR,aM,aL; varying vec4 vG,vR,vM,vL; varying vec3 vN;', vert: 'vG=vec4(aG.rgb*aG.rgb,aG.a);vR=vec4(aR.rgb*aR.rgb,aR.a);vM=aM;vL=vec4(aL.rgb*aL.rgb,aL.a);vN=normal;',
    fhead: 'varying vec4 vG,vR,vM,vL; varying vec3 vN;' + TEX,
    surf: /* glsl */`{ vec3 N=normalize(vN); vec3 P=vec3(vW.x+mod(uOrg.x,3072.),vW.y,vW.z+mod(uOrg.y,3072.)); float D=distance(vW,cameraPosition); float near=smoothstep(70.,12.,D),mid=smoothstep(900.,120.,D);
      vec4 g1=tx(0.,P.xz/3.),g2=tx(0.,P.xz/24.+.3),g3=tx(4.,P.xz/192.); float wide=(g2.a-.43)*1.1*mid+(g3.b-.5)*.7;
      vec4 s1=tx(1.,P.xz/3.),d1=tx(3.,P.xz/4.),l1=tx(6.,P.xz/2.);
      vec3 b=vec3(0.); vec4 r1,r2; float steep=smoothstep(.84,.62,N.y+(g2.b-.5)*.22+(g1.b-.5)*.12*near); 
      vec3 bump=vec3(g1.x-.5,0.,g1.y-.5)*.9*near; alb=vG.rgb*(1.+wide)*mix(1.,.42+g1.a*1.25,near*.85); ao=mix(1.,.55+.6*g1.b,near); gloss=0.;
      float lit_=vM.y; if(lit_>.02){ float k=smoothstep(0.,.35,lit_*1.35+(l1.b-.5)*.8*near-.25); alb=mix(alb,vec3(.105,.068,.036)*(.5+l1.a*1.5),k*.85); bump=mix(bump,vec3(l1.x-.5,0.,l1.y-.5)*1.1*near,k); }
      float loose=max(vG.a,vR.a); { float k=smoothstep(.32,.68,loose+(s1.b-.45)*.7*near+(g2.b-.5)*.35); vec4 q=mix(s1,d1,smoothstep(.3,.6,vR.a)); alb=mix(alb,vL.rgb*mix(1.,.3+q.a*1.25,near*.9+.1)*(1.+wide*.35),k); bump=mix(bump,vec3(q.x-.5,0.,q.y-.5)*1.15*near,k); ao=mix(ao,.6+.55*q.b,k*near); }
      if(steep>.01){ vec3 b1=vec3(0.),b2=vec3(0.); stone(8.,P,N,1./6.,b1,r1); stone(2.,P,N,1./48.,b2,r2); float k=smoothstep(.2,.7,steep+(r1.b-.5)*.5*near); float a=mix(1.,.35+r1.a*1.35,near*.9)*(.78+r2.a*.5); alb=mix(alb,vR.rgb*a,k); bump=mix(bump,b1*1.05*near+b2*.5*smoothstep(2600.,300.,D),k); ao=mix(ao,.45+.45*r2.b+.35*r1.b*near,k); gloss=.12*k;
        if(D<16.){ vec3 b3=vec3(0.); vec4 r3; stone(8.,P+5.,N,1./1.4,b3,r3); float c=smoothstep(16.,5.,D)*k; alb*=mix(1.,.5+r3.a,c*.75); bump+=b3*1.1*c; if(D<5.){ vec3 b4=vec3(0.); vec4 r4; stone(8.,P,N,3.1,b4,r4); float f=smoothstep(5.,1.2,D)*k; alb*=mix(1.,.55+r4.a*.9,f*.7); bump+=b4*.8*f; } } }
      float sn=max(vM.x,uFrost*.75*step(.3,1.-loose)); if(sn>.01){ vec4 w1=tx(4.,P.xz/8.); float k=smoothstep(.35,.6,sn*(1.-steep*.72)+(.5-g2.b)*.5+(1.-ao)*.1); alb=mix(alb,vec3(.56,.61,.68)*(.72+w1.a*.46),k); bump=mix(bump,vec3(w1.x-.5,0.,w1.y-.5)*.8*near,k); ao=mix(ao,1.,k); gloss=mix(gloss,.3,k); }
      float wt=max(vM.z,uWet*(1.-vM.x)*.8); alb*=1.-.5*wt; gloss=max(gloss,wt*(.25+.6*smoothstep(.45,.25,mix(g1.b,s1.b,.5))*uWet));
      n=normalize(N+bump); }`,
  }),
};
/** What moves a stone: at the edge of where rock is drawn it comes up out of the hill, `aBorn.x` says when if it is late, and the small ones that its faces are built up of grow out of it close by, taking on their own look as they do. aL is which way it goes, and which of the two it is. */
const ROCKV = /* glsl */`attribute vec4 aL; attribute vec3 aBorn; uniform float uTime; uniform vec3 uMe;
float vgone; vec3 risen(vec3 p){ vec3 w=(modelMatrix*vec4(p,1.)).xyz,to=(aL.xyz*255.-128.)/127.; float age=uTime-aBorn.x; bool small=aL.a>.002; float gone=small?smoothstep(13.,33.,distance(w,uMe)):max(smoothstep(330.,405.,distance(w.xz,uMe.xz)),age<0.?0.:1.-smoothstep(0.,3.,age)); vgone=small?gone:0.; return p+to*(small?${SHARED.SINK[1].toFixed(1)}:${SHARED.SINK[0].toFixed(1)})*gone; }`;
/** Rock: stones with flat faces. Whatever the light, a top is lighter than a side and a side than what is beneath; edges are worn pale, and what grows on top stops short of them. */
M.rock = matter('rock', {
  head: ROCKV + 'attribute vec4 aG,aR,aM,aE,aP,aQ,aS; varying vec4 vG,vR,vM,vE; varying vec3 vN,vBorn; varying vec2 vP; flat varying vec2 vQ; flat varying uint vS;', vert: 'vP=vec2(aP.x+aP.y*256.,aP.z+aP.w*256.)*(255./'+SHARED.FINE+'.); vQ=floor(vec2(aQ.x+aQ.y*256.,aQ.z+aQ.w*256.)*255.+.5)/'+SHARED.FINE+'.; { uvec4 q=uvec4(aS*255.+.5); vS=q.x|q.y<<8u|q.z<<16u|q.w<<24u; } transformed=risen(position); vG=vec4(aG.rgb*aG.rgb,aG.a); vR=vec4(aR.rgb*aR.rgb,aR.a*'+SHARED.OVER+'.-'+SHARED.BELOW+'.); vE=aE*'+SHARED.EDGE+'.; vM=aM; vN=normal; vBorn=vec3(uTime-aBorn.yz,vgone);',
  fhead: 'varying vec4 vG,vR,vM,vE; varying vec3 vN,vBorn; varying vec2 vP; flat varying vec2 vQ; flat varying uint vS;' + TEX + /* glsl */`
    uint stir(uint h,uint k){ h=(h^(k*0x9E3779B9u))*0x85EBCA6Bu; h^=h>>13u; h*=0xC2B2AE35u; return h^(h>>16u); } float unit(uint h,uint k){ return float(stir(h,k)>>8u)/16777216.; }
    /* which stone of a face a spot on it is in, by the very rule crags.rs builds them by: from where, how wide and high; and its number */
    vec4 piece(vec2 p,out uint id){ vec4 r=vec4(0.,0.,vQ); id=vS; float sheer=float(vS>>24u)/255.; for(int d=0;d<${SHARED.SPLITS};d++){ vec2 s=r.zw; bool across=s.x>s.y*(1.1+1.5*unit(id,1u)); float l=across?s.x:s.y; if(l<2.2*(across?.2:.15)) break;
      float stay=s.x>1.5||s.y>.85?sheer:s.x<.5&&s.y<.35?.62:.32+.4*sheer; if(unit(id,2u)<stay) break; float t=l*(.32+.36*unit(id,3u)); bool past=(across?p.x-r.x:p.y-r.y)>t; if(across){ if(past){ r.x+=t; r.z-=t; } else r.z=t; } else { if(past){ r.y+=t; r.w-=t; } else r.w=t; } id=stir(id,past?5u:4u); } return r; }`,
  surf: /* glsl */`{ float grain=fract(52.9829189*fract(dot(floor(gl_FragCoord.xy),vec2(.06711056,.00583715)))); if(vBorn.x>=0.&&vBorn.x/.9<grain||vBorn.y>=0.&&vBorn.y/.9>=grain) discard;
    vec3 N=normalize(vN); float here=1.-vBorn.z; vec3 P=vec3(vW.x+mod(uOrg.x,3072.),vW.y,vW.z+mod(uOrg.y,3072.)); float D=distance(vW,cameraPosition),near=smoothstep(70.,12.,D); vec3 b=vec3(0.),b1=vec3(0.),b2=vec3(0.); vec4 r1,r2,g1=tx(0.,P.xz/3.); stone(8.,P,N,1./6.,b1,r1); stone(2.,P,N,1./24.,b2,r2);
    float top=smoothstep(.45,.75,N.y),under=smoothstep(-.1,-.5,N.y); alb=vR.rgb*(vM.w*1.992)*mix(1.,.55+r1.a*.95,near*.8+.1)*(.76+r2.a*.5); b=b1*.6*near+b2*.35*smoothstep(400.,60.,D); ao=vM.y*mix(1.,.75+.4*r1.b,near); inCave=1.-smoothstep(.08,.33,vM.y); gloss=.06;
    if(D<16.){ vec3 b3=vec3(0.); vec4 r3; stone(8.,P+5.,N,1./1.4,b3,r3); float c=smoothstep(16.,5.,D); alb*=mix(1.,.62+r3.a*.76,c*.7); b+=b3*.55*c; }
    /* The stones a face is built of, painted: the same ones, where they will stand when someone is close enough for them to be made. Cracks between them, each of its own shade, lit from above as if it stood out. */
    vec3 lean=vec3(0.); if(vS!=0u){ uint id; vec4 r=piece(vP,id); vec2 q=vP-r.xy+(vec2(r1.b,r2.b)-.5)*.045*near*smoothstep(0.,.1,min(vP.x,vP.y)),w=fwidth(vP),m=min(q,r.zw-q); float px=max(w.x,w.y); bool bare=r.z>1.5||r.w>.85; float own=bare?1.:.86+.28*unit(id,9u),out_=bare?0.:unit(id,6u)<.07?-1.:unit(id,7u)<.4?.3:unit(id,7u)<.7?.6:1.;
      float seen_=smoothstep(.45,.1,px),wide=.003+.014*r1.b*r2.a; vec2 line=(1.-smoothstep(vec2(wide),vec2(wide)+max(w,vec2(.004)),m))*min(vec2(1.),wide*2.2/w); float crack=max(line.x,line.y); float band=.05+px; float up=(1.-smoothstep(0.,band,r.w-q.y))*max(out_,0.),low=(1.-smoothstep(0.,band*1.6,q.y))*max(out_,0.);
      alb*=mix(1.,own,seen_)*(1.-.5*crack*seen_)*(out_<0.?.62:1.)*(1.+seen_*(.3*up-.38*low)); ao*=1.-.4*crack*seen_; vec3 U=normalize(vec3(0.,1.,0.)-N*N.y); lean=U*(up-low)*.35*seen_; }
    /* how far it is to the edge of this face, and which way */
    float e=min(min(vE.x,vE.y),min(vE.z,vE.w)),fine=fwidth(e); vec3 px=dFdx(vW),py=dFdy(vW); vec3 rx=cross(py,N),ry=cross(N,px); float det=dot(px,rx); vec3 to=-(dFdx(e)*rx+dFdy(e)*ry)*sign(det); to/=max(length(to),1e-6);
    /* the margin is rough where the face is not: broken back unevenly, pitted, and turned over toward the edge */
    float wide=.035+.08*r1.b*r2.a+.012*min(D,30.)/6.,seen_=smoothstep(wide*2.,wide*.5,fine)*here,c=smoothstep(34.,16.,D)*seen_; vec3 pits=vec3(0.); float broken=.5; if(c>0.){ vec3 m1=vec3(0.),m2=vec3(0.); vec4 t1,t2; stone(8.,P+2.3,N,1./1.1,m1,t1); stone(2.,P+9.1,N,1./.5,m2,t2); broken=mix(.5,t1.a*.65+t2.b*.35,c); e=max(0.,e+(broken-.5)*.16*smoothstep(.0,.03,e)); pits=(m1*2.2+m2*1.5)*c; }
    float turned=wide*(1.1+1.6*broken),margin=(1.-smoothstep(turned*.5,turned*1.8,e))*seen_,rim=(1.-smoothstep(turned*.25,turned,e))*seen_; b+=pits*margin; ao*=1.-.5*margin*c*smoothstep(.55,.3,broken); alb*=1.+(broken-.5)*.7*margin*c;
    float grown=top*vG.a*smoothstep(.02,.3,e+(g1.b-.5)*.45-.05); alb=mix(alb,vG.rgb*(.62+g1.a*.95),grown); b=mix(b,vec3(g1.x-.5,0.,g1.y-.5)*.7*near,grown); rim*=1.-grown;
    /* soil and grass come up over the rock where it leaves the ground, in tongues, over whatever lies level with it */
    float lies=smoothstep(.12,-.12,vR.a-mix(.2,.42,top)*(.35+1.3*r1.b)-(r2.a-.5)*.35-(g1.b-.5)*.3*near)*smoothstep(.15,.6,N.y); alb=mix(alb,vG.rgb*mix(1.,.42+g1.a*1.25,near*.85),lies); b=mix(b,vec3(g1.x-.5,0.,g1.y-.5)*.9*near,lies); ao=mix(ao,mix(1.,.55+.6*g1.b,near),lies); rim*=1.-lies; lean*=1.-lies;
    alb=mix(alb,vec3(dot(alb,vec3(.33))),.2*rim)*(1.+.38*rim*(1.-under)); n=normalize(N+b+lean+to*rim*(.45+.35*broken*c));
    float sn=max(vM.x,uFrost*.75); if(sn>.01){ vec4 w1=tx(4.,P.xz/8.); float k=smoothstep(.35,.6,sn*(.2+.8*top)-.75*(1.-top)+(.5-r2.b)*.4); alb=mix(alb,vec3(.56,.61,.68)*(.72+w1.a*.46),k); ao=mix(ao,1.,k*.6); }
    /* a low sun would light the sides more than the tops: held under what a top would get here */
    const vec3 LUM=vec3(.3,.59,.11); float sky=dot(uAmbU,LUM),sun=dot(uLit,LUM),flat_=sun*max(uLamp.y,0.)+sky,mine=sun*max(dot(N,uLamp),0.)+sky*(.75+.25*N.y); alb*=mix(mix(clamp(.72*flat_/max(mine,1e-4),.4,.86),1.22,top),1.,lies)*(1.-.22*under);
    float wt=max(vM.z,uWet*.8); alb*=1.-.4*wt; gloss=max(gloss,wt*.3*uWet); }`,
});
/** Made things and animals: smooth where they curve, crisp where they are cut, with a worked surface. */
const made = (key, layer, scale, bump, side = 2) => matter(key, {
  side, head: 'attribute vec3 color3; attribute float glow; varying vec3 vC,vN,vO; varying float vGl;', vert: `vC=color3; vGl=glow; vO=position;\n#ifdef USE_INSTANCING\nvN=normalize(mat3(modelMatrix)*mat3(instanceMatrix)*normal);\n#else\nvN=normalize(mat3(modelMatrix)*normal);\n#endif`,
  fhead: 'varying vec3 vC,vN,vO; varying float vGl;' + TEX,
  surf: /* glsl */`{ n=facing(vN); vec3 b=vec3(0.); vec4 t; vec3 on=lying(vO); stone(${layer}.,vO+7.3,on,${scale},b,t); float k=1.-min(vGl*1.5,1.); alb=vC*mix(1.,.42+t.a*1.15,k); n=normalize(n+b*${bump}*k); ao=mix(1.,.6+.5*t.b,k); gloss=.06+uWet*.45; glow=vC*vGl*mix(.5,2.4,uNight); alb*=1.-uWet*.25; float up=smoothstep(.5,.85,n.y); alb=frosted(alb,.7*up*k); }`,
});
M.thing = made('thing', 2, '.45', '1.1'); M.wall = made('wall', 7, '.42', '1.5');

/* ---- Blocks: one small shape, drawn as every stone, plank, tile and plain wall. What each is made of is decided here. ---- */
const { PACK } = SHARED, BLOCKV = /* glsl */`attribute vec4 iP,iS,iC; attribute float bev;
vec3 h33(vec3 p){ p=fract(p*vec3(.1031,.1130,.0973)); p+=dot(p,p.yxz+33.33); return fract((p.xxy+p.yxx)*p.zyx)-.5; }
vec3 spin(vec3 p,float ax,float a){ if(a==0.) return p; float s=sin(a),c=cos(a); return ax<.5?vec3(p.x*c+p.z*s,p.y,-p.x*s+p.z*c):ax<1.5?vec3(p.x,p.y*c-p.z*s,p.y*s+p.z*c):vec3(p.x*c-p.y*s,p.x*s+p.y*c,p.z); }
void block(out vec3 at,out vec3 nl,out vec3 nw,out vec4 kind){ float k=mod(iS.w,${PACK[3]}.),room=floor(k/${PACK[2]}.); k=mod(k,${PACK[1]}.); float ax=floor(k/${PACK[0]}.),mt=k-ax*${PACK[0]}.; vec3 H=iS.xyz; float least=min(H.x,min(H.y,H.z)); bool raw=mt>9.5&&mt<11.5;
  float b=bev*min(raw?.075:mt>12.5?.03:mt>5.5&&mt<6.5?.08:.018,least*.4); vec3 p=position*(H-(1.-abs(normal))*b); if(bev>0.&&(raw||mt>12.5||mt>3.5&&mt<5.5)) p+=h33(position*3.1+iP.xyz*7.7)*min(raw?.07:.022,least*.3);
  at=p; nl=normal; nw=spin(normal,ax,iP.w); float dark=room<.5?0.:room<1.5?1.:step(.5,dot(normal,H.x<H.z?vec3(1.,0.,0.):vec3(0.,0.,1.))*(room<2.5?1.:-1.)); kind=vec4(mt,fract(dot(floor(iP.xyz*50.),vec3(.0731,.1171,.0593))),dark,0.); transformedAt=iP.xyz+spin(p,ax,iP.w); }`;
M.block = matter('block', {
  head: `varying vec3 vC,vN,vL,vO,vH; varying vec4 vK; varying float vGl; vec3 transformedAt; ${BLOCKV}`,
  vert: 'block(vO,vL,vN,vK); transformed=transformedAt; vH=iS.xyz; vO+=iP.xyz; vC=iC.rgb; vGl=iC.a; vN=normalize(mat3(modelMatrix)*vN);',
  fhead: 'varying vec3 vC,vN,vL,vO,vH; varying vec4 vK; varying float vGl; uniform vec3 uTurf,uDry;' + TEX + /* glsl */`
  /* stones in courses: cw long, ch high. Gives how dark the joint is, a tone for each stone, and a tilt at its edges */
  void bond(vec2 u,float cw,float ch,float jt,inout vec3 alb,inout vec2 tip,inout float ao){ float r=floor(u.y/ch); float x=u.x/cw-.5*mod(r,2.); vec2 id=vec2(floor(x),r); vec2 f=vec2(fract(x),fract(u.y/ch)); vec2 e=min(f,1.-f)*vec2(cw,ch); float h=h21(id*.73+3.1),w=fwidth(u.x)+fwidth(u.y); float n=vn(u*23.)*.007; float d=min(e.x,e.y)-n; float k=smoothstep(jt*.4,jt*.4+max(.008,w),d); k=mix(k,.9,smoothstep(ch*.25,ch*1.2,w)); alb*=mix(.62,1.,k)*(.8+.38*h); alb=mix(alb,alb*vec3(1.08,1.,.88),h21(id+9.)*.6); ao*=mix(.6,1.,k); float g=1.-smoothstep(ch*.12,ch*.5,w); tip+=g*vec2(e.x<.03?(f.x<.5?-1.:1.):0.,e.y<.03?(f.y<.5?-1.:1.):0.)*smoothstep(.034,.006,min(e.x,e.y))*.55+g*(vec2(h21(id+4.),h21(id+6.))-.5)*.12; }`,
  surf: /* glsl */`{ int m=int(vK.x+.5); n=normalize(vN); vec3 L=normalize(vL),a=abs(L); vec3 P=vO; float D=distance(vW,cameraPosition),near=smoothstep(60.,8.,D); bool top=a.y>max(a.x,a.z),xs=a.x>a.z; vec2 u=top?P.xz:xs?P.zy:P.xy; vec3 U1=top||!xs?vec3(1.,0.,0.):vec3(0.,0.,1.),V1=top?vec3(0.,0.,1.):vec3(0.,1.,0.); vec3 b=vec3(0.),b2=vec3(0.); vec4 t,t2; vec2 tip=vec2(0.); alb=vC; float s=vK.y; gloss=.02+uWet*.4;
    if(m==1||m==2){ stone(2.,P,L,.55,b,t); stone(4.,P,L,.09,b2,t2); alb*=(.62+t.a*.75)*(.72+t2.a*.5); if(top) ao=.85; else bond(u,m==1?.9:.45,m==1?.4:.15,m==1?.012:.014,alb,tip,ao); b*=m==1?.8:.5; ao*=.65+.45*t.b; }
    else if(m==11){ vec3 Q=vec3(P.x,P.y+.3,P.z); if(top) stone(2.,P,L,.5,b,t); else stone(7.,Q,L,1./3.6,b,t); stone(2.,P,L,.12,b2,t2); alb*=(.3+t.a*1.35)*(.62+t2.a*.8); b*=1.35; ao=.5+.6*t.b; }
    else if(m==3){ stone(4.,P,L,.35,b,t); stone(2.,P,L,.16,b2,t2); alb*=(.72+t.a*.5)*mix(1.,.6+t2.a*.75,.55); float wear=smoothstep(.66,.8,t2.b+.12*vn(u*6.)); alb=mix(alb,alb*vec3(.62,.52,.44),wear*.7); b=b*.35+b2*.3; ao=.85+.15*t.b; if(!top) alb*=mix(.72,1.,smoothstep(.0,.9,P.y+t2.b*.5)); }
    else if(m==4){ vec3 H=vH; bool alongV=top?H.z>H.x:H.y>(xs?H.z:H.x); vec2 q=alongV?u:u.yx; vec4 w=tx(5.,vec2(q.x*1.1+s*7.,q.y*.22+s*3.)),w2=tx(5.,vec2(q.x*4.+s*5.,q.y*.5)); alb*=(.55+w.a*.62)*(.72+w2.a*.42)*(.82+.36*s); tip=(alongV?vec2(w.x-.5,0.):vec2(0.,w.x-.5))*.7; float g=max(vH.x,max(vH.y,vH.z)); if(min(vH.x,min(vH.y,vH.z))<.2&&g>1.2){ float pl=(alongV?u.x:u.y)/.23; float e=abs(fract(pl)-.5)*2.; float k=smoothstep(.99,.93,e); if((top?min(H.x,H.z):min(H.y,xs?H.z:H.x))>.3){ alb*=mix(.4,1.,k)*(.85+.3*h21(vec2(floor(pl),s*50.))); } } ao=.75+.3*w.b; gloss=.08+uWet*.4; }
    else if(m==5){ bool zl=vH.z>vH.x; vec2 q=zl?vec2(P.z,P.x):vec2(P.x,P.z); float c=q.x/.3+floor(s*17.)*.5; float id=h21(vec2(floor(c),floor(s*911.))),e=abs(fract(c)-.5)*2.; alb*=(.68+.55*id)*mix(.32,1.,smoothstep(.99,.88,e)); vec4 w=tx(2.,q*.8+id); alb*=.6+w.a*.75; float tl=(fract(c)-.5)*1.5*near; b=(zl?vec3(0.,0.,tl):vec3(tl,0.,0.)); ao=.8; float mo=smoothstep(.62,.78,tx(4.,P.xz*.21).b); alb=mix(alb,uTurf*.8,mo*.5*smoothstep(.2,.7,n.y)); gloss=.12+uWet*.6; }
    else if(m==6){ bool zl=vH.z>vH.x; vec2 q=zl?vec2(P.z,P.x):vec2(P.x,P.z); vec4 w=tx(0.,vec2(q.x*1.7+s,q.y*.3)),w2=tx(0.,vec2(q.x*.4,P.y*.3+s)); alb*=(.35+w.a*1.1)*(.65+w2.a*.6); tip=vec2((w.x-.5)*1.2,0.); ao=.6+.5*w.b; }
    else if(m==7){ stone(2.,P,L,.9,b,t); alb*=.6+t.a*.7; b*=.4; gloss=.55; ao=.9; }
    else if(m==8){ float wv=.5+.5*sin(u.x*620.)*sin(u.y*620.)*smoothstep(3.,.6,D); stone(4.,P,L,.8,b,t); alb*=(.75+.25*wv)*(.6+t.a*.65); b*=.5; thin=.25; ao=.95; }
    else if(m==9){ alb*=.4; glow=vC*vGl*mix(vGl>.6?1.1:.16,vGl>.6?3.4:1.5,uNight)*(.8+.4*vn(u*3.)); gloss=.7; }
    else if(m==10){ stone(1.,P,L,.4,b,t); alb*=.5+t.a*.9; vec4 g=tx(0.,P.xz/2.6); float up=smoothstep(.3,.75,n.y+(t.b-.5)*.5)*step(.21,min(vH.x,vH.z)); alb=mix(alb,uTurf*(.2+g.a*.95),up); if(!top) alb=mix(alb,uTurf*(.14+g.a*.75),step(.4,vH.y)*.75*step(.6,min(vH.x,vH.z))); ao=.6+.4*t.b; b*=1.3; }
    else if(m==12){ stone(4.,P,L,.2,b,t); vec3 vd=normalize(cameraPosition-vW); float f=pow(1.-max(dot(vd,n),0.),2.); alb=mix(alb,alb.brg*1.2+.02,(.5+.5*sin(P.y*.35+f*5.+dot(P.xz,vec2(.2,.13))))*(.25+f))*(.75+t.a*.4); vec2 q=abs(fract(u*vec2(.7,.35))-.5); float ln=smoothstep(.012,.0,min(.5-q.x,.5-q.y)-.004); alb*=1.-.6*ln; b*=.12; gloss=.75; ao=.95; }
    else { stone(2.,P+s*5.,L,.5,b,t); stone(4.,P,L,.13,b2,t2); alb*=(.6+t.a*.75)*(.72+t2.a*.5)*(.9+.2*s); float tool=sin((u.x+u.y)*150.+t.b*6.)*smoothstep(7.,1.5,D)*.05; tip=vec2(tool); b*=.75; ao=.7+.4*t.b; alb=mix(alb,alb*vec3(.7,.78,.55),smoothstep(.6,.78,t2.b)*.4*smoothstep(-.2,.6,n.y)); }
    if(m==11||m>12){ float cr=smoothstep(0.,.07,vL.y+vH.y); ao*=mix(.42,1.,top?1.:cr); alb*=mix(.7,1.,top?1.:cr); }
    if(D<5.&&m!=9&&m!=8&&m!=12){ vec3 bm=vec3(0.); vec4 tm; stone(m==4?5.:2.,P+s,L,m==4?1.2:3.3,bm,tm); float c=smoothstep(5.,1.2,D); alb*=mix(1.,.55+tm.a*.9,c*(m==3?.35:.8)); b+=bm*c*(m==3?.3:.8); }
    vec3 w=b*.9*mix(.45,1.,near)+U1*tip.x+V1*tip.y; n=normalize(n+w-n*dot(w,n)*.5); if(vK.z>.5){ ao*=.26; } if(m!=9&&vK.z<.5&&n.y>.3) alb=frosted(alb,.7*smoothstep(.4,.8,n.y)); alb*=1.-.3*uWet*(1.-vK.z); }`,
});
/** What a shadow map keeps of a thing, but where `gone` says there is none of it. */
const depthOnly = (gone, head = '') => `#include <packing>\n${head} void main(){ ${gone ? `if(${gone}) discard; ` : ''}gl_FragColor=packDepthToRGBA(gl_FragCoord.z); }`;
M.rockShadow = new THREE.ShaderMaterial({ uniforms: U, vertexShader: `${ROCKV} void main(){ gl_Position=projectionMatrix*modelViewMatrix*vec4(risen(position),1.); }`, fragmentShader: depthOnly() });
M.blockShadow = new THREE.ShaderMaterial({ uniforms: U, vertexShader: `vec3 transformedAt; ${BLOCKV} void main(){ vec3 a,b,c; vec4 k; block(a,b,c,k); gl_Position=projectionMatrix*modelViewMatrix*vec4(transformedAt,1.); }`, fragmentShader: depthOnly() });
/** The one small shape: a cube, with cut corners near and without them far. */
const CUBE = [1, 0].map(cut => {
  const p = [], nn = [], id = {}, ix = []; for (let ax = 0; ax < 3; ax++) for (const s of [-1, 1]) for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { const v = [0, 0, 0], n = [0, 0, 0]; v[ax] = s; v[(ax + 1) % 3] = a; v[(ax + 2) % 3] = b; n[ax] = s; id[ax + v.join()] = p.length / 3; p.push(...v); nn.push(...n); }
  const tri = (a, b, c) => { const g = i => [p[i * 3] + nn[i * 3] * .1, p[i * 3 + 1] + nn[i * 3 + 1] * .1, p[i * 3 + 2] + nn[i * 3 + 2] * .1], A = g(a), B = g(b), C = g(c), u = B.map((x, i) => x - A[i]), v = C.map((x, i) => x - A[i]), k = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]; if (k[0] * (A[0] + B[0] + C[0]) + k[1] * (A[1] + B[1] + C[1]) + k[2] * (A[2] + B[2] + C[2]) > 0) ix.push(a, b, c); else ix.push(a, c, b); };
  for (let f = 0; f < 24; f += 4) { tri(f, f + 1, f + 2); tri(f, f + 2, f + 3); }
  if (cut) { for (let ax = 0; ax < 3; ax++) for (const s of [-1, 1]) for (const r of [-1, 1]) { const b = (ax + 1) % 3, c = (ax + 2) % 3, v = q => { const o = [0, 0, 0]; o[ax] = q; o[b] = s; o[c] = r; return o.join(); }; const [i, j, k, l] = [id[b + v(-1)], id[b + v(1)], id[c + v(1)], id[c + v(-1)]]; tri(i, j, k); tri(i, k, l); } for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) { const v = [x, y, z].join(); tri(id[0 + v], id[1 + v], id[2 + v]); } }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(nn, 3)); g.setAttribute('bev', new THREE.Float32BufferAttribute(Array(24).fill(cut), 1)); g.setIndex(ix); return g;
});
/** Lets go of a shape. One that shares another's numbers lets go only of its own: the rest stay on the card for whoever else uses them, or three.js would send them again. */
const letGo = g => { const { own } = g.userData; if (own) { for (const k in g.attributes) if (!own.includes(k)) g.deleteAttribute(k); g.setIndex(null); } g.dispose(); };
/** A shape that shares another's numbers, and has some of its `own`. Each instanced mesh needs one to itself: two on the same shape make three.js describe it to the card again at every draw. */
const twin = (g, own = {}, t = new THREE.BufferGeometry()) => { for (const k in g.attributes) t.setAttribute(k, g.attributes[k]); t.setIndex(g.index); for (const k in own) t.setAttribute(k, own[k]); t.userData.own = Object.keys(own); return t; };
/** Numbers four at a time, one after another in one buffer: for each instance, or if they are `bytes` for each vertex. */
const fours = (a, ...names) => { const n = names.length * 4, bytes = a instanceof Uint8Array, b = bytes ? new THREE.InterleavedBuffer(a, n) : new THREE.InstancedInterleavedBuffer(a, n); return Object.fromEntries(names.map((k, i) => [k, new THREE.InterleavedBufferAttribute(b, 4, i * 4, bytes)])); };
const perInstance = n => new THREE.InstancedBufferAttribute(new Float32Array(n * 4), 4);
const ballOf = b => new THREE.Sphere(new Vector3(b[0], b[1], b[2]), b[3]);
/** A piece of ground or of rock, with sixteen bytes to a corner, as world::Cover packs them, and four for each of the names in `more`; `flat` is how many numbers its directions have. */
function landGeom(q, flat, ...more) { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(q.pos, 3)); g.setAttribute('normal', new THREE.BufferAttribute(q.nor, flat, flat > 3)); const m = fours(q.mat, 'aG', 'aR', 'aM', 'aL', ...more); for (const k in m) g.setAttribute(k, m[k]); g.setIndex(new THREE.BufferAttribute(q.idx, 1)); g.boundingSphere = ballOf(q.ball); return g; }
/** A square of blocks from shape.js as one thing to draw, in its near and far shapes. */
function blockMesh(q) {
  const { a, lo, hi } = q, own = fours(a, 'iP', 'iS', 'iC'), ball = new THREE.Sphere(new Vector3(...lo.map((x, k) => (x + hi[k]) / 2)), Math.hypot(...lo.map((x, k) => (hi[k] - x) / 2)) + .3);
  q.geo = CUBE.map(c => { const g = twin(c, own, new THREE.InstancedBufferGeometry()); g.instanceCount = q.all; g.boundingSphere = ball; return g; });
  q.mesh = new THREE.Mesh(q.geo[1], M.block); q.mesh.castShadow = q.mesh.receiveShadow = true; q.mesh.customDepthMaterial = M.blockShadow; q.boxes = null; return q;
}

/** Someone else's material, lit by our sun and seen through our air: for the climber, whose cloth and skin are painted by their own shaders. */
function dress(m) {
  if (m.userData.dressed || !m.isMeshStandardMaterial) return m; m.userData.dressed = true; const was = m.onBeforeCompile, key = m.customProgramCacheKey();
  m.onBeforeCompile = (s, r) => { was?.call(m, s, r); Object.assign(s.uniforms, U);
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 vW;').replace('#include <fog_vertex>', 'vW=(modelMatrix*vec4(transformed,1.)).xyz;');
    let f = s.fragmentShader.replace('#include <shadowmap_pars_fragment>', '#include <shadowmap_pars_fragment>\n' + AIR + NOISE.replace(/\bvn\(/g, 'vnE(').replace(/\bh21\(/g, 'h21E(').replace(/\bfb\(/g, 'fbE(') + LIT);
    const cut = f.indexOf('#include <lights_physical_fragment>'), end = f.indexOf('#include <opaque_fragment>'); f = f.slice(0, cut) + `{ vec3 wn=inverseTransformDirection(normal,viewMatrix); outgoingLight0=lit(diffuseColor.rgb,wn,1.,0.,clamp(.75-roughnessFactor,0.,.8)*.6)+totalEmissiveRadiance; }\ngl_FragColor=vec4(max(through(outgoingLight0,vW),0.),1.);\n}`;
    s.fragmentShader = f.replace('void main() {', 'vec3 outgoingLight0; void main() {'); rotten(s, 'dressed'); };
  m.customProgramCacheKey = () => 'dressed' + key; m.needsUpdate = true; return m;
}

/** A made thing, as `creased` in shape.js leaves it. */
function madeGeom(q) { const g = new THREE.BufferGeometry(); if (!q) return g; [['position', q.pos, 3], ['normal', q.nor, 3], ['color3', q.col, 3], ['glow', q.glow, 1]].forEach(([n, a, c]) => g.setAttribute(n, new THREE.BufferAttribute(a, c))); g.boundingSphere = ballOf(q.ball); return g; }
/* ---- Grass: blades wrap round the walker and read their height, colour and thickness from a small map of the ground ---- */
const MAP_V = /* glsl */`uniform sampler2D uPatchA,uPatchB; uniform vec4 uPatch;
vec4 cellOf(vec2 p,out vec2 f){ vec2 q=(p-uPatch.xy)/uPatch.z; vec2 i=floor(q); f=q-i; return vec4(i,i+1.); }
vec4 tri(sampler2D t,vec4 c,vec2 f){ ivec2 a=ivec2(c.xy); vec4 u=texelFetch(t,a+ivec2(1,0),0),v=texelFetch(t,a+ivec2(0,1),0);
  if(f.x+f.y<1.){ vec4 o=texelFetch(t,a,0); return o+f.x*(u-o)+f.y*(v-o); } vec4 o=texelFetch(t,a+1,0); return o+(1.-f.x)*(v-o)+(1.-f.y)*(u-o); }`;
/** One ring of grass; `mow` in stage.js says how much and how far. */
function makeGrass(tall, wide) {
  const g = new THREE.InstancedBufferGeometry(), y = [0, .3, .62], w = [1, .86, .56], p = []; y.forEach((v, i) => p.push(-w[i], v, 0, w[i], v, 0)); p.push(0, 1, 0);
  g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(Array(7).fill([0, 1, 0]).flat(), 3)); g.setIndex([0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4, 4, 5, 6]);
  const uSpan = { value: new Vector4(1, tall, wide, 0) }, m = matter('grass', { side: 2, u: { uSpan },
    head: `attribute vec4 off; varying vec3 vC,vN; varying float vY; uniform vec4 uSpan; uniform float uTime,uGust; uniform vec2 uWind,uOrg; uniform vec3 uMe; uniform float uRoofed; ${MAP_V}`,
    vert: /* glsl */`{ float L=uSpan.x; vec2 b=off.xy*L-mod(uOrg,L); vec2 p=b+L*floor((uMe.xz-b)/L+.5); vec2 f; vec4 c=cellOf(p,f); vC=vec3(0.); vN=vec3(0.,1.,0.); vY=position.y; transformed=vec3(p.x,-9000.,p.y);
      if(c.x>=0.&&c.y>=0.&&c.z<uPatch.w&&c.w<uPatch.w){ vec4 A=tri(uPatchA,c,f),B=tri(uPatchB,c,f); float rr=distance(p,uMe.xz);
        float d=A.y*mix(1.,smoothstep(7.,12.,rr),uRoofed)*smoothstep(L*.5,L*.36,rr)*smoothstep(uSpan.w*.55,uSpan.w+.01,rr); float keep=smoothstep(off.z-.1,off.z+.1,d*1.55);
        if(keep>.02){ float cl=fract(sin(dot(floor(p/1.7),vec2(12.9,78.2)))*43758.5); float h=uSpan.y*B.w*(.5+off.w*.75)*(.75+.5*cl)*keep; float an=off.z*43.+cl*2.; vec2 s=vec2(cos(an),sin(an)); float y=position.y;
          float front=dot(p,uWind)*.11-uTime*2.2; float gu=uGust*(.5+.5*sin(front)+.35*sin(front*2.3+cl*5.)); vec2 bend=uWind*gu*.75+vec2(s.y,-s.x)*(.2+.55*off.w)+vec2(sin(uTime*3.+off.w*40.),cos(uTime*2.6+off.z*50.))*.07*uGust;
          vec2 a=p-uMe.xz; float q=length(a); bend+=a/max(q,.05)*smoothstep(.9,.1,q)*1.5; float bl=min(length(bend),1.5);
          vec2 o=p+s*position.x*uSpan.z*(.7+.6*off.w)*keep+bend*h*y*y; transformed=vec3(o.x,A.x-.04+h*y*(1.-.3*bl*y),o.y);
          float dry=smoothstep(.62,1.,off.w*.55+cl*.6); vC=B.rgb*mix(vec3(1.05,1.1,.95),vec3(1.7,1.4,1.),dry)*(.75+.55*fract(off.w*91.)); vN=normalize(vec3(A.z,1.,A.w)*1.4+vec3(s.y,.2,-s.x)*.55*(off.z>.5?1.:-1.)+vec3(s.x,0.,s.y)*position.x*.5); } } }`,
    fhead: 'varying vec3 vC,vN; varying float vY;', surf: '{ n=normalize(vN); alb=vC*mix(.4,1.55,vY); ao=mix(.3,1.05,vY); thin=.9*vY; gloss=.1*vY+uWet*.25; alb=frosted(alb,.7*vY); }' });
  const o = new THREE.Mesh(g, m); o.frustumCulled = false; o.receiveShadow = true;
  o.mow = (count, span, hole) => {
    uSpan.value.x = span; uSpan.value.w = hole; g.instanceCount = count; o.visible = count > 0; if ((g.attributes.off?.count || 0) >= count) return;
    const r = new Float32Array(count * 4); for (let i = 0; i < r.length; i++) r[i] = Math.random(); g.dispose(); delete g._maxInstanceCount; g.setAttribute('off', new THREE.InstancedBufferAttribute(r, 4)); };
  return o;
}

/* ---- Sky ---- */
const skyMat = new THREE.ShaderMaterial({
  uniforms: U, side: 1, depthWrite: false, depthTest: false,
  vertexShader: 'varying vec3 vD; void main(){vD=position;vec4 p=projectionMatrix*vec4(mat3(viewMatrix)*position,1.);gl_Position=p.xyww;}',
  fragmentShader: /* glsl */`varying vec3 vD; ${AIR} ${NOISE} uniform vec3 uMoon; uniform float uBow;
  float puff(vec2 p){ float n=fb(p+fb(p*1.9+7.)*.35); float big=vn(p*.32+3.); return n*.8+big*.32; }
  void main(){ vec3 d=normalize(vD); float up=d.y; vec3 c=haze(d);
    float st=uNight*smoothstep(-.02,.3,up)*(1.-uCover*.8);
    if(st>.01){ vec3 a=abs(d); vec2 p=a.y>a.x&&a.y>a.z?d.xz/a.y:a.x>a.z?d.yz/a.x+7.:d.xy/a.z+13.; for(int k=0;k<3;k++){ vec2 g=p*(k==0?28.:k==1?70.:140.); vec2 i=floor(g); float r=h21(i+float(k)*31.); vec2 o=fract(g)-.5-(vec2(h21(i+3.),h21(i+9.))-.5)*.7; float b=smoothstep(.1,.0,length(o)*(k==0?1.4:1.))*smoothstep(k==2?.7:.8,1.,r)*(.75+.25*sin(uTime*2.+r*90.)); c+=st*b*mix(vec3(.75,.88,1.3),vec3(1.3,1.,.75),h21(i+5.))*(k==0?1.6:.8); }
      vec3 ax=normalize(vec3(.5,.35,-.6)); float w=dot(d,ax); float mw=exp(-w*w*16.); float f=fb(d.xz*4.+d.y*3.); c+=st*mw*(f*f*vec3(.16,.17,.24)-.02*smoothstep(.45,.7,fb(d.zx*7.+d.y*5.))); }
    { float m=dot(d,uMoon); float r=.0235; float q=sqrt(max(0.,2.-2.*m))/r; if(q<1.05&&m>0.){ vec3 x=normalize(cross(uMoon,vec3(0.,1.,0.))),y=cross(x,uMoon); vec2 p=vec2(dot(d,x),dot(d,y))/r; vec3 N=vec3(p,sqrt(max(0.,1.-dot(p,p)))); float ph=max(dot(N,normalize(vec3(.75,.2,.62))),0.); float mar=smoothstep(.42,.62,fb(p*1.7+4.)); c=mix(c,vec3(1.,.96,.88)*(ph*(1.-.42*mar))*(.35+uNight*1.6)+c*.6,smoothstep(1.03,.97,q)*(1.-uCover*.7)); } c+=vec3(.45,.55,.8)*pow(max(m,0.),260.)*.22*uNight; }
    float s=dot(d,uSun); c+=uSunC*smoothstep(.99988,.99994,s)*26.*(1.-uCover*.9)*step(-.05,uSun.y);
    if(uBow>.01){ float a=acos(clamp(dot(d,-uSun),-1.,1.)); float t=(a-.705)/.036; if(t>0.&&t<1.) c+=uBow*smoothstep(0.,.25,t)*smoothstep(1.,.75,t)*vec3(smoothstep(.45,.85,t),smoothstep(.15,.5,t)*smoothstep(.95,.6,t),smoothstep(.55,.1,t))*.32*smoothstep(-.02,.1,up); }
    if(up>.0){ float fade=smoothstep(.0,.13,up); vec2 pl=d.xz/(up+.06); vec2 org=(uOrg-uDrift)/2700.+cameraPosition.xz/2700.;
      vec2 hp=pl*.55+org*.35; float ci=fb(vec2(hp.x*1.1+hp.y*.4,hp.y*3.4-hp.x)); c=mix(c,uSkyH*.9+uSunC*(.2+.5*pow(max(s,0.),6.)),smoothstep(.5,.85,ci)*fade*.32*(1.-uNight*.8));
      vec2 p=pl*.8+org*1.9; float cv=uCover; float lo=.86-cv*.5,hi=lo+.26-cv*.06; float n=puff(p); float k=smoothstep(lo,hi,n);
      if(k>.004){ vec2 l=normalize(uSun.xz+1e-4)*(.1+.14*(1.-max(uSun.y,0.))); float o=0.; for(int i=1;i<4;i++) o+=smoothstep(lo,hi+.1,puff(p+l*float(i)*.6)); float thick=smoothstep(lo,hi+.35,n); float light=exp(-o*.62-thick*1.1); float edge=pow(max(s,0.),7.)*exp(-thick*3.5);
        vec3 lt=uSunC*(light*.95+edge*1.5+.05)+mix(uSkyZ,uSkyH,.62)*(.85-.32*thick); lt*=1.-uRain*.42; lt+=uFlash*vec3(1.6,1.7,2.)*thick; c=mix(c,mix(haze(vec3(d.x,.02,d.z)),lt,smoothstep(.0,.22,up)),k*fade); } }
    if(uVeil.z>0.) c=mix(c,veiled(d),uVeil.z);
    gl_FragColor=vec4(max(c,0.),1.); }`,
});
const sky = new THREE.Mesh(new THREE.SphereGeometry(1, 32, 24), skyMat); sky.frustumCulled = false; sky.renderOrder = -10;

/* ---- Water, built only where the generator says there is some. Mirrors last frame's picture of the shore. ---- */
const waterMat = new THREE.ShaderMaterial({
  uniforms: U, transparent: true, side: 2,
  vertexShader: 'attribute vec3 aD; varying vec3 vW,vF; void main(){vec4 p=modelMatrix*vec4(position,1.); vW=p.xyz; vF=aD; gl_Position=projectionMatrix*viewMatrix*p;}',
  fragmentShader: /* glsl */`varying vec3 vW,vF; ${AIR} ${NOISE} uniform vec3 uWater; uniform sampler2D uPrev,uPrevD; uniform mat4 uView,uProj;
  float zAt(vec2 q){ float z=texture2D(uPrevD,q).r*2.-1.; return -uProj[3][2]/(z+uProj[2][2]); }
  vec3 mirror(vec3 r,vec3 v,float l){ vec3 sk=haze(r); vec3 p=(uView*vec4(vW,1.)).xyz,d=mat3(uView)*r; float st=max(.35,l*.02); float t=st; for(int i=0;i<30;i++){ vec3 q=p+d*t; if(q.z>-.1) break; vec4 c=uProj*vec4(q,1.); vec2 u=c.xy/c.w*.5+.5; if(u.x<0.||u.x>1.||u.y>1.||u.y<0.) break; float z=-zAt(u); float g=-q.z-z; if(g>0.&&g<st*3.+t*.12&&z<4500.){ vec2 e=min(u,1.-u); return mix(sk,texture2D(uPrev,u).rgb,smoothstep(0.,.08,min(e.x,e.y))); } t+=st; st*=1.17; } return sk; }
  vec3 wave(vec2 p,float s){ vec4 a=texture(uTex,vec3(p/8.+uTime*vec2(.018,.011)*s,4.)),b=texture(uTex,vec3(p.yx/3.-uTime*vec2(.03,.022)*s,4.)),c=texture(uTex,vec3(p/32.+uTime*.004,4.)); return vec3((a.xy-.5)*.9+(b.xy-.5)*.55+(c.xy-.5)*.8,a.b*.6+b.b*.4); }
  void main(){ vec3 v=vW-cameraPosition; float l=length(v); v/=l; vec2 P=vW.xz+mod(uOrg,3072.); float dep=max(vF.x,0.); float run=length(vF.yz); vec3 gn=normalize(cross(dFdx(vW),dFdy(vW))); if(gn.y<0.) gn=-gn; float fall=smoothstep(.985,.8,gn.y);
    vec3 w; if(run>.05){ vec2 fl=vF.yz*(1.5+fall*4.); float a=fract(uTime*.35),b=fract(uTime*.35+.5); w=mix(wave(P-fl*a*2.8,.3),wave(P-fl*b*2.8+3.3,.3),abs(a*2.-1.)); w.xy*=1.5; } else w=wave(P,1.); float calm=.25+.5*uGust+run*.8+uRain; float far=1./(1.+l*.012);
    if(uRain>.05&&l<60.){ vec2 g=P*2.4; for(int k=0;k<2;k++){ vec2 i=floor(g),f=fract(g)-.5; float r=h21(i+float(k)*9.); float t=fract(uTime*1.3+r*7.); float q=length(f)-t*.42; w.xy+=normalize(f+1e-4)*sin(q*34.)*smoothstep(.1,0.,abs(q))*(1.-t)*uRain*.9; g=g*1.4+5.; } }
    vec3 n=normalize(vec3(w.x*calm*far,1.,w.y*calm*far)+vec3(gn.x,0.,gn.z)); float nv=max(dot(-v,n),0.02); float fr=.02+.98*pow(1.-nv,5.); vec3 r=reflect(v,n); r.y=abs(r.y)+.002;
    float sh=1.-clouds(vW.xz)*.75; vec3 deep=uWater*(uAmbU*.55+uLit*sh*.34); float ab=1.-exp(-dep*mix(1.15,.8,fr)-.05);
    vec3 col=mix(deep,mirror(r,v,l),fr); vec3 h=normalize(uLamp-v); col+=uLit*sh*(pow(max(dot(n,h),0.),900.)*9.+pow(max(dot(n,h),0.),120.)*.35);
    float fo=smoothstep(.55,.25,dep+.25*sin(uTime*.9+w.z*9.))*smoothstep(.42,.6,w.z)*smoothstep(.02,.1,dep)*.5*(1.-run); fo=max(fo,fall*smoothstep(.36,.6,w.z)); fo=max(fo,run*smoothstep(.62,.75,w.z)*.35); col=mix(col,vec3(.75,.8,.82)*(uAmbU*.7+uLit*sh*.55),fo);
    float al=max(max(ab,fr),fo)*smoothstep(-.02,.06,vF.x); gl_FragColor=vec4(max(through(col,vW),0.),al); }`,
});

/* ---- Things in the air: rain, snow, dust, leaves on the wind, seeds in the sun, fireflies ---- */
const Air = (() => {
  const N = 2600, g = new THREE.BufferGeometry(), p = new Float32Array(N * 6), k = new Float32Array(N * 2), e = new Float32Array(N * 2);
  for (let i = 0; i < N; i++) { const a = [Math.random(), Math.random(), Math.random()], q = Math.random(); for (let j = 0; j < 2; j++) { p.set(a, (i * 2 + j) * 3); k[i * 2 + j] = q; e[i * 2 + j] = j; } }
  g.setAttribute('position', new THREE.BufferAttribute(p, 3)); g.setAttribute('k', new THREE.BufferAttribute(k, 1)); g.setAttribute('e', new THREE.BufferAttribute(e, 1));
  const move = `attribute float k,e; varying float vA,vK; uniform float uTime,uFall,uAmt,uBlow,uNight; uniform vec2 uWind,uOrg; vec3 at(float t){ vec3 q=position*44.; q.y-=uFall*t*(.8+.4*k); q.xz+=uWind*uBlow*t; q.x+=sin(t*.7+k*40.)*uFlut; q.z+=cos(t*.6+k*70.)*uFlut; q.y+=sin(t*.9+k*90.)*uFlut*.5; return q; }`.replace('uniform vec2', 'uniform float uFlut; uniform vec2');
  const wrap = 'float L=44.; vec3 c=cameraPosition; vec3 o=vec3(mod(uOrg.x,L),0.,mod(uOrg.y,L)); vec3 b=at(uTime)-o; vec3 q=mod(b-c+L*.5,L)-L*.5+c;';
  const u = { ...U, uFall: F(0), uAmt: F(0), uBlow: F(1), uFlut: F(1), uDot: F(.05), uTint: K(), uFly: F(0), uPx: F(800), uSpin: F(0) };
  const rain = new THREE.LineSegments(g, new THREE.ShaderMaterial({ uniforms: u, transparent: true, depthWrite: false, vertexShader: `${move} void main(){ ${wrap} float d=distance(q,c); q+=vec3(uWind.x*uBlow,-uFall,uWind.y*uBlow)*e*-.028; vA=step(k,uAmt)*smoothstep(22.,14.,d)*(1.-e*.8); vK=k; gl_Position=projectionMatrix*viewMatrix*vec4(q,1.); }`, fragmentShader: 'varying float vA; uniform vec3 uAmbU,uLit; void main(){ gl_FragColor=vec4((uAmbU*.8+uLit*.12),vA*.3); }' }));
  const dots = new THREE.Points(g, new THREE.ShaderMaterial({ uniforms: u, transparent: true, depthWrite: false, vertexShader: `${move} uniform float uDot,uPx,uFly; void main(){ ${wrap} float d=distance(q,c); vA=step(k,uAmt)*step(e,.5)*smoothstep(22.,14.,d)*smoothstep(.3,1.4,d); if(uFly>.5) vA*=smoothstep(.55,.95,sin(uTime*1.2+k*70.))*step(q.y-c.y,2.2); vK=k; vec4 v=viewMatrix*vec4(q,1.); gl_Position=projectionMatrix*v; gl_PointSize=vA>0.?uDot*(.6+.8*k)*uPx/-v.z:0.; }`,
    fragmentShader: 'varying float vA,vK; uniform vec3 uTint,uAmbU,uLit; uniform float uSpin,uFly,uTime; void main(){ vec2 p=gl_PointCoord-.5; if(uSpin>.5){ float a=uTime*(1.5+vK*2.)+vK*30.; p=mat2(cos(a),-sin(a),sin(a),cos(a))*p; p.x*=1.3+1.2*abs(sin(a*1.7)); } float r=length(p); if(r>.5) discard; vec3 c=uFly>.5?uTint*3.:uTint*(uAmbU*.8+uLit*.35); gl_FragColor=vec4(c,vA*(uFly>.5?pow(1.-r*2.,1.6):smoothstep(.5,.3,r)*.9)); }' }));
  rain.frustumCulled = dots.frustumCulled = false; rain.renderOrder = dots.renderOrder = 6; const o = new THREE.Group(); o.add(rain, dots);
  return { o, u, set({ rain: r, snow, leaves, dust, seeds, fly, leaf }) {
    const s = (fall, blow, flut, dot, amt, tint, spin = 0, f = 0) => { u.uFall.value = fall; u.uBlow.value = blow; u.uFlut.value = flut; u.uDot.value = dot; u.uAmt.value = amt; u.uTint.value.set(...tint); u.uSpin.value = spin; u.uFly.value = f; };
    rain.visible = r > .02 && !(snow > .02); dots.visible = !rain.visible; dots.material.blending = fly > .02 ? 2 : 1;
    if (snow > .02) s(1.3, 3.2, .8, .05, snow, [1, 1, 1]); else if (r > .02) s(15, 5, 0, .1, r, [1, 1, 1]); else if (leaves > .02) s(1.1, 3.5, 1.3, .11, leaves * .12, leaf, 1); else if (dust > .02) s(.05, 6, .7, .035, dust, [.8, .62, .42]); else if (fly > .02) s(0, .1, 1.7, .09, fly * .12, [.85, 1, .3], 0, 1); else s(-.02, .6, .9, .022, seeds * .25, [1, .97, .85]);
  } };
})();

/* ---- The darkroom: contact shadows, glow, shafts of light, and a film response ---- */
const Film = (() => {
  const cam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1), sc = new THREE.Scene(), q = new THREE.Mesh(new THREE.PlaneGeometry(2, 2)); q.frustumCulled = false; sc.add(q);
  const vs = 'varying vec2 vUv; void main(){vUv=uv;gl_Position=vec4(position.xy,0.,1.);}', mk = (u, f) => new THREE.ShaderMaterial({ depthTest: false, depthWrite: false, uniforms: u, vertexShader: vs, fragmentShader: 'varying vec2 vUv;\n' + f });
  const H = THREE.HalfFloatType, rt = (w, h, o = {}) => new THREE.WebGLRenderTarget(w, h, { type: H, depthBuffer: false, ...o }); const sun = new Vector3(), ahead = new Vector3(); let a = [], k = 0, ao, b1, b2, b3, W = 0, Hh = 0;
  const uAO = { n: F(12), d: F(null), P: U.uProj, I: U.uIProj, px: { value: new Vector2() } }, uB = { t: F(null), px: { value: new Vector2() }, cut: F(0) }, uS = { n: F(26), t: F(null), d: F(null), s: { value: new Vector2() }, on: F(0) }, uC = { t: F(null), d: F(null), ao: F(null), b1: F(null), b2: F(null), rays: F(null), bloom: F(1), shine: F(0), ex: F(1), P: U.uProj, time: U.uTime, under: F(0), soft: F(1), px: { value: new Vector2() }, tint: { value: new Vector3(1, 1, 1) } };
  const mAO = mk(uAO, `uniform sampler2D d; uniform mat4 P,I; uniform vec2 px; uniform int n; vec3 at(vec2 u){ vec4 p=I*vec4(vec3(u,texture2D(d,u).r)*2.-1.,1.); return p.xyz/p.w; } void main(){ float z=texture2D(d,vUv).r; if(z>.99999){ gl_FragColor=vec4(1.); return; } vec3 p=at(vUv); vec3 N=normalize(cross(dFdx(p),dFdy(p))); float r=clamp(-p.z*.035,.35,7.); float an=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))))*6.283; float o=0.; for(int i=0;i<n;i++){ float f=(float(i)+.5)/float(n); float a=an+float(i)*2.4; vec2 uu=vUv+vec2(cos(a)*P[0][0],sin(a)*P[1][1])*r*sqrt(f)*.5/-p.z; vec3 v=at(uu)-p; float l=length(v); o+=max(0.,dot(v,N)/max(l,.001)-.08)*smoothstep(r*1.6,r*.4,l); } gl_FragColor=vec4(clamp(1.-o/float(n)*1.9,0.,1.)); }`);
  const mB = mk(uB, 'uniform sampler2D t; uniform vec2 px; uniform float cut; void main(){ vec3 c=vec3(0.); float w=0.; for(int i=-2;i<=2;i++) for(int j=-2;j<=2;j++){ float k=exp(-float(i*i+j*j)*.32); vec3 s=min(texture2D(t,vUv+vec2(float(i),float(j))*px).rgb,vec3(14.)); if(cut>0.){ float m=max(s.r,max(s.g,s.b)); s*=max(0.,m-cut)/max(m,.001); } c+=s*k; w+=k; } gl_FragColor=vec4(c/w,1.); }');
  const mS = mk(uS, 'uniform sampler2D t,d; uniform vec2 s; uniform float on; uniform int n; void main(){ vec3 c=vec3(0.); vec2 u=vUv,e=(s-vUv)/float(n); float w=1.; u+=e*fract(sin(dot(gl_FragCoord.xy,vec2(12.9,78.2)))*43758.5); for(int i=0;i<n;i++){ if(u.x>0.&&u.x<1.&&u.y>0.&&u.y<1.) c+=step(.99999,texture2D(d,u).r)*min(texture2D(t,u).rgb,vec3(5.))*w; u+=e; w*=pow(.95,26./float(n)); } gl_FragColor=vec4(c/float(n)*on*smoothstep(1.1,.0,distance(vUv,s)),1.); }');
  const mC = mk(uC, `uniform sampler2D t,d,ao,b1,b2,rays; uniform float ex,time,under,soft,bloom,shine; uniform vec2 px; uniform mat4 P; uniform vec3 tint;
    vec3 film(vec3 x){ x=mat3(.842479,.0423282,.0423756,.0784336,.878468,.0784336,.0792237,.0791661,.879142)*x; x=clamp((log2(max(x,1e-6))+12.47393)/16.5,0.,1.); vec3 a=x*x,b=a*a; x=15.5*b*a-40.14*b*x+31.96*b-6.868*a*x+.4298*a+.1191*x-.00232; float l=dot(x,vec3(.2126,.7152,.0722)); x=l+(pow(max(x,0.),vec3(1.22))*1.06-l)*1.16; x=mat3(1.19687,-.0528968,-.0529716,-.0980209,1.1519,-.0980434,-.0990297,-.0989612,1.15107)*x; return pow(max(x,0.),vec3(2.2)); }
    void main(){ vec2 u=vUv; if(under>.5) u+=vec2(sin(u.y*30.+time*2.),cos(u.x*26.+time*1.7))*.003; vec3 c=texture2D(t,u).rgb; float z=texture2D(d,u).r; float dist=P[3][2]/((z*2.-1.)+P[2][2])*-1.; if(soft>.5&&z<.99999){ float o=0.; for(int i=0;i<4;i++) o+=texture2D(ao,u+(vec2(float(i%2),float(i/2))-.5)*px*3.).r; c*=mix(1.,o*.25,smoothstep(700.,60.,abs(dist))); }
      c+=(texture2D(b1,u).rgb*.12+texture2D(b2,u).rgb*.1)*bloom+texture2D(rays,u).rgb*.42*shine; if(under>.5) c=mix(c*vec3(.35,.75,.8),vec3(.01,.05,.06),.4); c*=ex*tint; vec2 q=vUv-.5; c*=1.-dot(q,q)*.5; c=film(c); c=mix(c*12.92,1.055*pow(max(c,0.),vec3(1./2.4))-.055,step(.0031308,c)); c+=(fract(sin(dot(gl_FragCoord.xy+fract(time)*61.,vec2(12.9898,78.233)))*43758.5453)-.5)/160.; gl_FragColor=vec4(c,1.); }`);
  const pass = (R, m, to) => { q.material = m; R.setRenderTarget(to); R.render(sc, cam); };
  return {
    uC,
    size(w, h) {
      W = Math.max(2, w | 0); Hh = Math.max(2, h | 0); [...a, ao, b1, b2, b3].forEach(t => t?.dispose()); const fine = Q.ao > 1 ? 0 : 1, long = Q.rays > 1 ? 1 : 2;
      a = [0, 1].map(() => { const t = rt(W, Hh, { depthBuffer: true, samples: Q.aa && 1 << Q.aa }); t.depthTexture = new THREE.DepthTexture(W, Hh, THREE.UnsignedIntType); return t; });
      ao = rt(W >> fine, Hh >> fine, { type: THREE.UnsignedByteType }); b1 = rt(W >> 2, Hh >> 2); b2 = rt(W >> 4, Hh >> 4); b3 = rt(W >> long, Hh >> long); uAO.n.value = fine ? 12 : 24; uS.n.value = long > 1 ? 26 : 60;
    },
    /** Has the steps compiled, off this thread if the browser can. */
    compile(R) { const all = new THREE.Scene(); for (const m of [mAO, mB, mS, mC]) all.add(new THREE.Mesh(q.geometry, m)); return R.compileAsync(all, cam); },
    /** With `all`, every step is taken whether or not it is wanted, so that each is compiled. */
    draw(R, scene, cam3, all) {
      const t = a[k], p = a[k ^= 1]; U.uPrev.value = p.texture; U.uPrevD.value = p.depthTexture; U.uView.value.copy(cam3.matrixWorldInverse); U.uProj.value.copy(cam3.projectionMatrix); U.uIProj.value.copy(cam3.projectionMatrixInverse);
      R.setRenderTarget(t); R.render(scene, cam3); const auto = R.shadowMap.autoUpdate; R.shadowMap.autoUpdate = false; uC.t.value = t.texture; uC.d.value = t.depthTexture; uC.soft.value = Q.ao ? 1 : 0; uC.px.value.set(1 / W, 1 / Hh);
      if (Q.ao || all) { uAO.d.value = t.depthTexture; pass(R, mAO, ao); } uC.ao.value = ao.texture;
      if (Q.bloom || all) { uB.t.value = t.texture; uB.cut.value = 1.1; uB.px.value.set(2 / W, 2 / Hh); pass(R, mB, b1); uB.cut.value = 0; uB.t.value = b1.texture; uB.px.value.set(6 / W, 6 / Hh); pass(R, mB, b2); } uC.bloom.value = Q.bloom; uC.b1.value = b1.texture; uC.b2.value = b2.texture;
      sun.copy(U.uSun.value).multiplyScalar(500).add(cam3.position).project(cam3); const fr = cam3.getWorldDirection(ahead).dot(U.uSun.value), on = fr > .1 && Q.rays ? Math.min(1, (fr - .1) * 2) * U.uDay.value * (1 - U.uCover.value * .6) : 0;
      if (on > 0 || all) { uS.on.value = on; uS.s.value.set(sun.x * .5 + .5, sun.y * .5 + .5); uS.t.value = t.texture; uS.d.value = t.depthTexture; pass(R, mS, b3); } uC.shine.value = on > 0 ? 1 : 0; uC.rays.value = b3.texture;
      pass(R, mC, null); R.shadowMap.autoUpdate = auto;
    },
  };
})();
const beamMat = (c, o) => new THREE.ShaderMaterial({ transparent: true, depthWrite: false, side: 2, blending: 2, uniforms: { c: { value: new Color(c) }, o: { value: o } }, vertexShader: 'varying vec2 u;void main(){u=uv;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}', fragmentShader: 'varying vec2 u;uniform vec3 c;uniform float o;void main(){gl_FragColor=vec4(c,o*pow(1.-u.y,1.5));}' });
/** Smoke or spray: soft round puffs that rise, spread and drift. */
const newPuff = () => new THREE.ShaderMaterial({ uniforms: { ...U, c: K(), o: F(.5), px: F(800) }, transparent: true, depthWrite: false, vertexShader: 'attribute vec2 s; varying float a; uniform float px; void main(){ a=s.y; vec4 v=modelViewMatrix*vec4(position,1.); gl_Position=projectionMatrix*v; gl_PointSize=min(400.,s.x*px/-v.z); }', fragmentShader: `varying float a; uniform vec3 c,uAmbU,uLit; uniform float o; void main(){ vec2 p=gl_PointCoord-.5; float r=length(p)*2.; if(r>1.) discard; gl_FragColor=vec4(c*(uAmbU*.7+uLit*(.35-.3*p.y)),a*o*(1.-r*r)*(1.-r*r)); }` });

const puffMat = newPuff();
