// Everything about how it looks: light, haze, ground, leaves, grass, water, sky, and the darkroom work at the end.
const { Vector2, Vector3, Vector4, Color, Matrix4 } = THREE;
const V = (x = 0, y = 0, z = 0) => ({ value: new Vector3(x, y, z) }), F = x => ({ value: x }), K = () => ({ value: new Color() });
const U = { // shared by every material
  uTime: F(0), uSun: V(0, 1, 0), uLamp: V(0, 1, 0), uLit: K(), uSunC: K(), uSkyZ: K(), uSkyH: K(), uAmbU: K(), uAmbD: K(), uNight: F(0), uDay: F(1),
  uFog: F(1 / 4200), uMist: F(0), uMistY: F(0), uCover: F(.35), uRain: F(0), uWet: F(0), uFrost: F(0), uWind: { value: new Vector2(1, 0) }, uGust: F(.4), uDrift: { value: new Vector2() }, uFlash: F(0), uOpen: F(1),
  uMe: V(), uSize: F(1), uOrg: { value: new Vector2() }, uTex: F(null), uLeaf: F(null), uPatchA: F(null), uPatchB: F(null), uPatch: { value: new Vector4(0, 0, 2, 96) },
  uMoon: V(0, 1, 0), uWater: K(), uPrev: F(null), uPrevD: F(null), uView: { value: new Matrix4() }, uProj: { value: new Matrix4() }, uIProj: { value: new Matrix4() }, uStars: F(0), uBow: F(0), uRing: { value: new Vector4(0, 0, -1, 0) },
  uTurf: K(), uDry: K(), uLp: { value: Array.from({ length: 6 }, () => new Vector4(0, -999, 0, 0)) }, uLc: { value: Array.from({ length: 6 }, () => new Color(1, .6, .3)) },
};
const NOISE = /* glsl */`float h21(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);} float vn(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h21(i),h21(i+vec2(1,0)),f.x),mix(h21(i+vec2(0,1)),h21(i+1.),f.x),f.y);} float fb(vec2 p){float a=.5,s=0.;for(int i=0;i<5;i++){s+=a*vn(p);p=mat2(1.6,1.2,-1.2,1.6)*p+17.;a*=.5;}return s;}`;
const AIR = /* glsl */`
uniform float uTime,uNight,uDay,uFog,uMist,uMistY,uCover,uRain,uWet,uFrost,uGust,uFlash; uniform vec3 uSun,uLamp,uLit,uSunC,uSkyZ,uSkyH,uAmbU,uAmbD; uniform vec2 uWind,uDrift,uOrg; uniform highp sampler2DArray uTex;
/* the colour of a great deal of air in a direction */
vec3 haze(vec3 d){ float s=max(dot(d,uSun),0.); float up=max(d.y,0.); float t=1.-exp(-up*4.2); vec3 c=mix(uSkyH,uSkyZ,t); float low=1.-smoothstep(0.,.55,up);
  c+=uSunC*(pow(s,5.)*.11*low+pow(s,28.)*.16+pow(s,220.)*.3)*(1.-uCover*.75); return c+uFlash*vec3(.5,.55,.7)*(1.-.6*up); }
float clouds(vec2 p){ vec2 q=(p+uOrg-uDrift)/2700.; float n=textureLod(uTex,vec3(q,4.),2.).b*.62+textureLod(uTex,vec3(q*3.1+.37,4.),1.).b*.38; return smoothstep(.62-uCover*.32,.75-uCover*.2,n); }
vec3 through(vec3 c,vec3 w){ vec3 v=w-cameraPosition; float l=length(v); vec3 d=v/max(l,.001);
  float hy=max(0.,(cameraPosition.y+w.y)*.5); float k=l*uFog*(1.+uRain*2.6)*exp(-hy/900.); vec3 e=exp(-k*vec3(.8,1.,1.32)-k*k*.35); vec3 hz=haze(vec3(d.x,max(d.y,0.)*.35+.012,d.z)); c=c*e+hz*(1.-e);
  if(uMist>.003){ float H=16.; float a=(cameraPosition.y-uMistY)/H,b=(w.y-uMistY)/H; float q=abs(a-b)<.01?exp(-max(a,-1.)):(exp(-max(b,-1.))-exp(-max(a,-1.)))/(a-b); float m=1.-exp(-uMist*l*.011*clamp(q,0.,3.)); c=mix(c,uSkyH*.72+uSunC*(.1+.22*pow(max(dot(d,uSun),0.),6.)),m); }
  return c; }
`;
const LIT = /* glsl */`
varying vec3 vW; uniform vec4 uRing,uLp[6]; uniform vec3 uLc[6];
#if defined(USE_SHADOWMAP) && NUM_DIR_LIGHT_SHADOWS > 2
float tap(sampler2D m,vec3 c,float px){ float s=0.; for(int i=0;i<9;i++){ vec2 o=vec2(float(i%3)-1.,float(i/3)-1.)*px; s+=step(c.z,unpackRGBAToDepth(texture2D(m,c.xy+o))); } return s/9.; }
float inside(vec3 c){ vec2 a=abs(c.xy-.5); return step(max(a.x,a.y),.485)*step(c.z,1.); }
float sunlight(){ vec3 a=vDirectionalShadowCoord[0].xyz; if(inside(a)>0.) return tap(directionalShadowMap[0],a-vec3(0.,0.,.0007),1./2048.); vec3 b=vDirectionalShadowCoord[1].xyz; if(inside(b)>0.) return tap(directionalShadowMap[1],b-vec3(0.,0.,.0011),1./2048.); vec3 c=vDirectionalShadowCoord[2].xyz; if(inside(c)>0.) return mix(1.,tap(directionalShadowMap[2],c-vec3(0.,0.,.0022),1./2048.),smoothstep(.485,.4,max(abs(c.x-.5),abs(c.y-.5)))); return 1.; }
#else
float sunlight(){ return 1.; }
#endif
/* sun, sky and bounce; thin things let light through; wet things shine */
vec3 lit(vec3 alb,vec3 n,float ao,float thin,float gloss){ vec3 v=normalize(cameraPosition-vW); float s=sunlight()*(1.-clouds(vW.xz+uLamp.xz/max(uLamp.y,.2)*500.)*.8*(1.-uNight)); float nl=dot(n,uLamp); if(thin>0.) nl=nl>-.4?(nl+.4)/1.4:nl;
  vec3 sun=uLit*s; vec3 amb=mix(uAmbD,uAmbU,n.y*.5+.5)+uFlash*vec3(.8,.9,1.2)*max(n.y*.5+.5,0.); vec3 c=alb*(sun*max(nl,0.)+amb*ao);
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
      .replace('#include <opaque_fragment>', `vec3 alb=vec3(.5),n=vec3(0.,1.,0.),glow=vec3(0.); float ao=1.,thin=0.,gloss=0.,alpha=1.;\n${surf}\ngl_FragColor=vec4(max(through(lit(alb,n,ao,thin,gloss)+glow,vW),0.),alpha);`);
  };
  m.customProgramCacheKey = () => key;
  return m;
}

/* ---- Ground: colours from the generator, close detail from baked textures blended by height, stone projected from the side on cliffs ---- */
const TEX = /* glsl */`
vec4 tx(float l,vec2 p){ return texture(uTex,vec3(p,l)); }
void stone(float l,vec3 p,vec3 n,float sc,inout vec3 b,out vec4 t){ vec3 w=pow(abs(n),vec3(5.)); w/=w.x+w.y+w.z; vec4 X=tx(l,p.zy*sc),Y=tx(l,p.xz*sc),Z=tx(l,p.xy*sc); t=X*w.x+Y*w.y+Z*w.z; vec3 a=vec3(0.,X.y-.5,X.x-.5)*w.x+vec3(Y.x-.5,0.,Y.y-.5)*w.y+vec3(Z.x-.5,Z.y-.5,0.)*w.z; b+=a; }
`;
const M = {
  land: matter('land', {
    head: 'attribute vec4 aG,aR,aM,aL; varying vec4 vG,vR,vM,vL; varying vec3 vN;', vert: 'vG=vec4(aG.rgb*aG.rgb,aG.a);vR=vec4(aR.rgb*aR.rgb,aR.a);vM=aM;vL=aL*aL;vN=normal;',
    fhead: 'varying vec4 vG,vR,vM,vL; varying vec3 vN;' + TEX,
    surf: /* glsl */`{ vec3 N=normalize(vN); vec3 P=vec3(vW.x+mod(uOrg.x,3072.),vW.y,vW.z+mod(uOrg.y,3072.)); float D=distance(vW,cameraPosition); float near=smoothstep(70.,12.,D),mid=smoothstep(900.,120.,D);
      vec4 g1=tx(0.,P.xz/3.),g2=tx(0.,P.xz/24.+.3),g3=tx(4.,P.xz/192.); float wide=(g2.a-.43)*1.1*mid+(g3.b-.5)*.7;
      vec4 s1=tx(1.,P.xz/3.),d1=tx(3.,P.xz/4.),l1=tx(6.,P.xz/2.);
      vec3 b=vec3(0.); vec4 r1,r2; float steep=smoothstep(.84,.62,N.y+(g2.b-.5)*.22+(g1.b-.5)*.12*near); 
      vec3 bump=vec3(g1.x-.5,0.,g1.y-.5)*.9*near; alb=vG.rgb*(1.+wide)*mix(1.,.42+g1.a*1.25,near*.85); ao=mix(1.,.55+.6*g1.b,near); gloss=0.;
      float lit_=vM.y; if(lit_>.02){ float k=smoothstep(0.,.35,lit_*1.35+(l1.b-.5)*.8*near-.25); alb=mix(alb,vec3(.105,.068,.036)*(.5+l1.a*1.5),k*.85); bump=mix(bump,vec3(l1.x-.5,0.,l1.y-.5)*1.1*near,k); }
      float loose=max(vG.a,vR.a); { float k=smoothstep(.32,.68,loose+(s1.b-.45)*.7*near+(g2.b-.5)*.35); vec4 q=mix(s1,d1,smoothstep(.3,.6,vR.a)); alb=mix(alb,vL.rgb*mix(1.,.3+q.a*1.25,near*.9+.1)*(1.+wide*.35),k); bump=mix(bump,vec3(q.x-.5,0.,q.y-.5)*1.15*near,k); ao=mix(ao,.6+.55*q.b,k*near); }
      if(steep>.01){ vec3 b1=vec3(0.),b2=vec3(0.); stone(2.,P,N,1./6.,b1,r1); stone(2.,P,N,1./48.,b2,r2); float k=smoothstep(.2,.7,steep+(r1.b-.5)*.5*near); float a=mix(1.,.35+r1.a*1.35,near*.9)*(.5+r2.a*1.15); alb=mix(alb,vR.rgb*a,k); bump=mix(bump,b1*1.5*near+b2*1.9*smoothstep(2600.,300.,D),k); ao=mix(ao,.45+.45*r2.b+.35*r1.b*near,k); gloss=.12*k; }
      float sn=max(vM.x,uFrost*.75*step(.3,1.-loose)); if(sn>.01){ vec4 w1=tx(4.,P.xz/9.); float k=smoothstep(.35,.6,sn*(1.-steep*.72)+(.5-g2.b)*.5+(1.-ao)*.1); alb=mix(alb,vec3(.56,.61,.68)*(.72+w1.a*.46),k); bump=mix(bump,vec3(w1.x-.5,0.,w1.y-.5)*.8*near,k); ao=mix(ao,1.,k); gloss=mix(gloss,.3,k); }
      float wt=max(vM.z,uWet*(1.-vM.x)*.8); alb*=1.-.5*wt; gloss=max(gloss,wt*(.25+.6*smoothstep(.45,.25,mix(g1.b,s1.b,.5))*uWet));
      n=normalize(N+bump); }`,
  }),
  leaf: matter('leaf', {
    side: 2, cover: true, head: 'attribute vec4 aC; varying vec4 vC; varying vec2 vU; varying vec3 vN,vO;' + 'uniform float uTime,uGust,uOpen; uniform vec2 uWind; uniform vec3 uMe;', 
    vert: SWAYV(), fhead: 'varying vec4 vC; varying vec2 vU; varying vec3 vN,vO; uniform sampler2D uLeaf; uniform float uOpen;' + TEX,
    surf: /* glsl */`{ n=normalize(vN); if(vU.x<0.){ vec3 b=vec3(0.); vec4 t; if(vU.x<-1.5){ vec3 gx=dFdx(vO),gy=dFdy(vO); t=textureGrad(uTex,vec3(atan(vO.z,vO.x)*.32,vO.y*.28,5.),vec2(length(gx.xz),gx.y)*.4,vec2(length(gy.xz),gy.y)*.4); b=normalize(cross(vec3(0.,1.,0.),n)+1e-4)*(t.x-.5)*.8; } else stone(2.,vO,n,.4,b,t); alb=vC.rgb*(.3+t.a*1.4); n=normalize(n+b*1.6); ao=.55+.5*t.b; gloss=.1+uWet*.4; if(vU.x>-1.5){ float k=smoothstep(.45,.85,n.y+(t.b-.5))*(1.-uFrost); alb=mix(alb,vec3(.13,.14,.05),k*.35); } }
      else { vec4 t=texture2D(uLeaf,vU,-.6); float a=t.a; a=(a-.42)/max(fwidth(a),.0001)+.5; if(a<.08) discard; alpha=clamp(a,0.,1.); vec3 c=mix(vec3(.12,.16,.05),vC.rgb,t.g)*(t.r*1.7); alb=c; if(!gl_FrontFacing) alb*=1.05; thin=.75; ao=clamp(.5+vC.a*.6,.45,1.1); alpha*=smoothstep(.35,1.5,distance(vW,cameraPosition)); if(alpha<.04) discard; gloss=uWet*.2; } alb=mix(alb,vec3(.8,.85,.9),uFrost*.5*smoothstep(.2,.8,n.y)); }`,
  }),
};
function SWAYV() { // wind moves a plant as one gust front crossing the country, then flutters its leaves
  return /* glsl */`{ vU=uv; vO=position; mat3 im=mat3(instanceMatrix); float s2=dot(im[0],im[0]); vec3 ip=(modelMatrix*instanceMatrix*vec4(0.,0.,0.,1.)).xyz; vN=normalize(im*normal); float r=fract(sin(dot(floor(ip.xz*3.),vec2(12.9,78.2)))*43758.5);
    vC=vec4(aC.rgb*(.78+.44*r)*vec3(1.+.14*(fract(r*7.)-.5),1.,1.-.1*fract(r*7.)),clamp(length(position.xz)*.16+position.y*.03+.25,0.,1.));
    float h=position.y*sqrt(s2); float front=dot(ip.xz,uWind)*.035-uTime*1.3; float g=uGust*(.45+.55*sin(front)+.3*sin(front*2.7+r*3.)); vec2 d=uWind*g*h*h*.0032; d+=vec2(sin(uTime*2.1+r*6.),cos(uTime*1.7+r*9.))*uGust*h*.006;
    float fl=aC.a*uGust*.11; vec3 w=vec3(d.x,0.,d.y)+vec3(sin(uTime*5.+position.x*4.+position.z*3.),sin(uTime*4.3+position.z*5.),cos(uTime*4.7+position.y*4.))*fl;
    if(h<1.6){ vec2 a=ip.xz-uMe.xz; float q=length(a); w.xz+=a/max(q,.1)*smoothstep(1.2,.2,q)*h*.6; }
    transformed+=transpose(im)*w/s2; }`;
}
M.leafShadow = new THREE.ShaderMaterial({ side: 2, uniforms: U, vertexShader: `attribute vec4 aC; varying vec4 vC; varying vec2 vU; varying vec3 vN,vO; uniform float uTime,uGust; uniform vec2 uWind; uniform vec3 uMe; void main(){ vec3 transformed=position; ${SWAYV()} gl_Position=projectionMatrix*modelViewMatrix*instanceMatrix*vec4(transformed,1.); }`,
  fragmentShader: '#include <packing>\nuniform sampler2D uLeaf; varying vec2 vU; void main(){ if(vU.x>=0.&&texture2D(uLeaf,vU).a<.4) discard; gl_FragColor=packDepthToRGBA(gl_FragCoord.z); }' });
/** Made things and animals: smooth where they curve, crisp where they are cut, with a worked surface. */
const made = (key, layer, scale, bump, side = 2) => matter(key, {
  side, head: 'attribute vec3 color3; attribute float glow; varying vec3 vC,vN,vO; varying float vGl;', vert: `vC=color3; vGl=glow; vO=position;\n#ifdef USE_INSTANCING\nvN=normalize(mat3(modelMatrix)*mat3(instanceMatrix)*normal);\n#else\nvN=normalize(mat3(modelMatrix)*normal);\n#endif`,
  fhead: 'varying vec3 vC,vN,vO; varying float vGl;' + TEX,
  surf: /* glsl */`{ n=normalize(vN); if(!gl_FrontFacing&&dot(n,vW-cameraPosition)>0.) n=-n; vec3 b=vec3(0.); vec4 t; vec3 on=abs(normalize(cross(dFdx(vO),dFdy(vO)))); stone(${layer}.,vO+7.3,on,${scale},b,t); float k=1.-min(vGl*1.5,1.); alb=vC*mix(1.,.42+t.a*1.15,k); n=normalize(n+b*${bump}*k); ao=mix(1.,.6+.5*t.b,k); gloss=.06+uWet*.45; glow=vC*vGl*mix(.5,2.4,uNight); alb*=1.-uWet*.25; float up=smoothstep(.5,.85,n.y); alb=mix(alb,vec3(.8,.85,.9),uFrost*.7*up*k); }`,
});
M.thing = made('thing', 2, '.45', '1.1'); M.wall = made('wall', 7, '.42', '1.5'); M.hide = made('hide', 0, '1.7', '.55'); M.mark = M.thing;

/* ---- Blocks: one small shape, drawn as every stone, plank, tile and plain wall. What each is made of is decided here. ---- */
const BLOCKV = /* glsl */`attribute vec4 iP,iS,iC; attribute float bev;
vec3 h33(vec3 p){ p=fract(p*vec3(.1031,.1130,.0973)); p+=dot(p,p.yxz+33.33); return fract((p.xxy+p.yxx)*p.zyx)-.5; }
vec3 spin(vec3 p,float ax,float a){ if(a==0.) return p; float s=sin(a),c=cos(a); return ax<.5?vec3(p.x*c+p.z*s,p.y,-p.x*s+p.z*c):ax<1.5?vec3(p.x,p.y*c-p.z*s,p.y*s+p.z*c):vec3(p.x*c-p.y*s,p.x*s+p.y*c,p.z); }
void block(out vec3 at,out vec3 nl,out vec3 nw,out vec4 kind){ float k=iS.w,room=floor(k/512.); k-=room*512.; k=mod(k,128.); float ax=floor(k/32.),mt=k-ax*32.; vec3 H=iS.xyz; float least=min(H.x,min(H.y,H.z)); bool raw=mt<.5||mt>10.5&&mt<11.5||mt>9.5&&mt<10.5;
  float b=bev*min(raw?.075:mt>12.5?.03:mt>5.5&&mt<6.5?.08:.018,least*.4); vec3 p=position*(H-(1.-abs(normal))*b); if(bev>0.&&(raw||mt>12.5||mt>3.5&&mt<5.5)) p+=h33(position*3.1+iP.xyz*7.7)*min(raw?.07:.022,least*.3);
  at=p; nl=normal; nw=spin(normal,ax,iP.w); float dark=room<.5?0.:room<1.5?1.:step(.5,dot(normal,H.x<H.z?vec3(1.,0.,0.):vec3(0.,0.,1.))*(room<2.5?1.:-1.)); kind=vec4(mt,fract(dot(floor(iP.xyz*50.),vec3(.0731,.1171,.0593))),dark,0.); transformedAt=iP.xyz+spin(p,ax,iP.w); }`;
M.block = matter('block', {
  head: `varying vec3 vC,vN,vL,vO,vH; varying vec4 vK; varying float vGl; vec3 transformedAt; ${BLOCKV}`,
  vert: 'block(vO,vL,vN,vK); transformed=transformedAt; vH=iS.xyz; vO+=iP.xyz; vC=iC.rgb; vGl=iC.a; vN=normalize(mat3(modelMatrix)*vN);',
  fhead: 'varying vec3 vC,vN,vL,vO,vH; varying vec4 vK; varying float vGl; uniform vec3 uTurf,uDry;' + TEX + /* glsl */`
  /* stones in courses: cw long, ch high. Gives how dark the joint is, a tone for each stone, and a tilt at its edges */
  void bond(vec2 u,float cw,float ch,float jt,inout vec3 alb,inout vec2 tip,inout float ao){ float r=floor(u.y/ch); float x=u.x/cw-.5*mod(r,2.); vec2 id=vec2(floor(x),r); vec2 f=vec2(fract(x),fract(u.y/ch)); vec2 e=min(f,1.-f)*vec2(cw,ch); float h=h21(id*.73+3.1),w=fwidth(u.x)+fwidth(u.y); float n=vn(u*23.)*.007; float d=min(e.x,e.y)-n; float k=smoothstep(jt*.4,jt*.4+max(.008,w),d); k=mix(k,.9,smoothstep(ch*.25,ch*1.2,w)); alb*=mix(.62,1.,k)*(.8+.38*h); alb=mix(alb,alb*vec3(1.08,1.,.88),h21(id+9.)*.6); ao*=mix(.6,1.,k); float g=1.-smoothstep(ch*.12,ch*.5,w); tip+=g*vec2(e.x<.03?(f.x<.5?-1.:1.):0.,e.y<.03?(f.y<.5?-1.:1.):0.)*smoothstep(.034,.006,min(e.x,e.y))*.55+g*(vec2(h21(id+4.),h21(id+6.))-.5)*.12; }`,
  surf: /* glsl */`{ int m=int(vK.x+.5); n=normalize(vN); vec3 L=normalize(vL),a=abs(L); vec3 P=vO; float D=distance(vW,cameraPosition),near=smoothstep(60.,8.,D); bool top=a.y>max(a.x,a.z),xs=a.x>a.z; vec2 u=top?P.xz:xs?P.zy:P.xy; vec3 U1=top||!xs?vec3(1.,0.,0.):vec3(0.,0.,1.),V1=top?vec3(0.,0.,1.):vec3(0.,1.,0.); vec3 b=vec3(0.),b2=vec3(0.); vec4 t,t2; vec2 tip=vec2(0.); alb=vC; float s=vK.y; gloss=.02+uWet*.4;
    if(m==0){ vec3 Q=P+vec3(s*3.); stone(2.,Q,L,1./4.5,b,t); stone(2.,P,L,1./26.,b2,t2); alb*=mix(1.,.34+t.a*1.35,.4+.6*near)*(.5+t2.a*1.1); float bed=vn(vec2(P.y*5.+t2.b*2.,s*40.+dot(P.xz,vec2(.13,.11)))); alb*=.8+.4*bed; vec3 b3=vec3(0.); vec4 t3; stone(2.,Q,L,1./1.15,b3,t3); alb*=mix(1.,.5+t3.a*1.,near*.75); b=b*1.1+b2*1.2+b3*1.1*near; ao=(.5+.5*t.b)*mix(1.,.6+.6*t3.b,near); gloss=uWet*.35; alb=mix(alb,vec3(.33,.34,.26)*(.4+t3.a*.9),smoothstep(.62,.72,t2.b+.25*vn(u*2.3)-.12)*.55*near); float up=smoothstep(.35,.8,n.y+(t2.b-.5)*.7+(t.b-.5)*.5); if(vGl>1.){ alb=mix(alb,vec3(.58,.63,.7),smoothstep(.25,.6,n.y)*(vGl-1.)); } else { vec4 g=tx(0.,P.xz/2.6); alb=mix(alb,mix(uTurf,uDry,smoothstep(.3,.7,t2.b))*(.22+g.a*.95),up*smoothstep(.05,.4,vGl)); alb=mix(alb,alb*vec3(.72,.8,.55),smoothstep(.55,.75,t2.a)*.35*(1.-up)); } }
    else if(m==1||m==2){ stone(2.,P,L,.55,b,t); stone(4.,P,L,.09,b2,t2); alb*=(.62+t.a*.75)*(.72+t2.a*.5); if(top) ao=.85; else bond(u,m==1?.9:.45,m==1?.4:.15,m==1?.012:.014,alb,tip,ao); b*=m==1?.8:.5; ao*=.65+.45*t.b; }
    else if(m==11){ vec3 Q=vec3(P.x,P.y+.3,P.z); if(top) stone(2.,P,L,.5,b,t); else stone(7.,Q,L,1./3.6,b,t); stone(2.,P,L,.12,b2,t2); alb*=(.3+t.a*1.35)*(.62+t2.a*.8); b*=1.35; ao=.5+.6*t.b; }
    else if(m==3){ stone(4.,P,L,.35,b,t); stone(2.,P,L,.16,b2,t2); alb*=(.72+t.a*.5)*mix(1.,.6+t2.a*.75,.55); float wear=smoothstep(.66,.8,t2.b+.12*vn(u*6.)); alb=mix(alb,alb*vec3(.62,.52,.44),wear*.7); b=b*.35+b2*.3; ao=.85+.15*t.b; if(!top) alb*=mix(.72,1.,smoothstep(.0,.9,P.y+t2.b*.5)); }
    else if(m==4){ vec3 H=vH; bool alongV=top?H.z>H.x:H.y>(xs?H.z:H.x); vec2 q=alongV?u:u.yx; vec4 w=tx(5.,vec2(q.x*1.1+s*7.,q.y*.22+s*3.)),w2=tx(5.,vec2(q.x*4.+s*5.,q.y*.5)); alb*=(.55+w.a*.62)*(.72+w2.a*.42)*(.82+.36*s); tip=(alongV?vec2(w.x-.5,0.):vec2(0.,w.x-.5))*.7; float g=max(vH.x,max(vH.y,vH.z)); if(min(vH.x,min(vH.y,vH.z))<.2&&g>1.2){ float pl=(alongV?u.x:u.y)/.23; float e=abs(fract(pl)-.5)*2.; float k=smoothstep(.99,.93,e); if((top?min(H.x,H.z):min(H.y,xs?H.z:H.x))>.3){ alb*=mix(.4,1.,k)*(.85+.3*h21(vec2(floor(pl),s*50.))); } } ao=.75+.3*w.b; gloss=.08+uWet*.4; }
    else if(m==5){ bool zl=vH.z>vH.x; vec2 q=zl?vec2(P.z,P.x):vec2(P.x,P.z); float c=q.x/.3+floor(s*17.)*.5; float id=h21(vec2(floor(c),floor(s*911.))),e=abs(fract(c)-.5)*2.; alb*=(.68+.55*id)*mix(.32,1.,smoothstep(.99,.88,e)); vec4 w=tx(2.,q*.8+id); alb*=.6+w.a*.75; float tl=(fract(c)-.5)*1.5*near; b=(zl?vec3(0.,0.,tl):vec3(tl,0.,0.)); ao=.8; float mo=smoothstep(.62,.78,tx(4.,P.xz*.21).b); alb=mix(alb,uTurf*.8,mo*.5*smoothstep(.2,.7,n.y)); gloss=.12+uWet*.6; }
    else if(m==6){ bool zl=vH.z>vH.x; vec2 q=zl?vec2(P.z,P.x):vec2(P.x,P.z); vec4 w=tx(0.,vec2(q.x*1.7+s,q.y*.3)),w2=tx(0.,vec2(q.x*.4,P.y*.3+s)); alb*=(.35+w.a*1.1)*(.65+w2.a*.6); tip=vec2((w.x-.5)*1.2,0.); ao=.6+.5*w.b; }
    else if(m==7){ stone(2.,P,L,.9,b,t); alb*=.6+t.a*.7; b*.4; gloss=.55; ao=.9; }
    else if(m==8){ float wv=.5+.5*sin(u.x*620.)*sin(u.y*620.)*smoothstep(3.,.6,D); stone(4.,P,L,.8,b,t); alb*=(.75+.25*wv)*(.6+t.a*.65); b*=.5; thin=.25; ao=.95; }
    else if(m==9){ alb*=.4; glow=vC*vGl*mix(vGl>.6?1.1:.16,vGl>.6?3.4:1.5,uNight)*(.8+.4*vn(u*3.)); gloss=.7; }
    else if(m==10){ stone(1.,P,L,.4,b,t); alb*=.5+t.a*.9; vec4 g=tx(0.,P.xz/2.6); float up=smoothstep(.3,.75,n.y+(t.b-.5)*.5)*step(.21,min(vH.x,vH.z)); alb=mix(alb,uTurf*(.2+g.a*.95),up); if(!top) alb=mix(alb,uTurf*(.14+g.a*.75),step(.4,vH.y)*.75*step(.6,min(vH.x,vH.z))); ao=.6+.4*t.b; b*=1.3; }
    else if(m==12){ stone(4.,P,L,.2,b,t); vec3 vd=normalize(cameraPosition-vW); float f=pow(1.-max(dot(vd,n),0.),2.); alb=mix(alb,alb.brg*1.2+.02,(.5+.5*sin(P.y*.35+f*5.+dot(P.xz,vec2(.2,.13))))*(.25+f))*(.75+t.a*.4); vec2 q=abs(fract(u*vec2(.7,.35))-.5); float ln=smoothstep(.012,.0,min(.5-q.x,.5-q.y)-.004); alb*=1.-.6*ln; b*=.12; gloss=.75; ao=.95; }
    else { stone(2.,P+s*5.,L,.5,b,t); stone(4.,P,L,.13,b2,t2); alb*=(.6+t.a*.75)*(.72+t2.a*.5)*(.9+.2*s); vec3 e=vH-abs(vO-floor(vO/1.)*0.-vO); float tool=sin((u.x+u.y)*150.+t.b*6.)*smoothstep(7.,1.5,D)*.05; tip=vec2(tool); b*=.75; ao=.7+.4*t.b; alb=mix(alb,alb*vec3(.7,.78,.55),smoothstep(.6,.78,t2.b)*.4*smoothstep(-.2,.6,n.y)); }
    if(m==0||m==11||m>12){ float cr=smoothstep(0.,m==0?.2:.07,vL.y+vH.y); ao*=mix(.42,1.,top?1.:cr); alb*=mix(.7,1.,top?1.:cr); }
    if(D<5.&&m!=9&&m!=8&&m!=12){ vec3 bm=vec3(0.); vec4 tm; stone(m==4?5.:2.,P+s,L,m==4?1.2:3.3,bm,tm); float c=smoothstep(5.,1.2,D); alb*=mix(1.,.55+tm.a*.9,c*(m==3?.35:.8)); b+=bm*c*(m==3?.3:.8); }
    vec3 w=b*.9*mix(.45,1.,near)+U1*tip.x+V1*tip.y; n=normalize(n+w-n*dot(w,n)*.5); if(vK.z>.5){ ao*=.26; } if(m!=9&&m!=0&&vK.z<.5&&n.y>.3) alb=mix(alb,vec3(.8,.85,.9),uFrost*.7*smoothstep(.4,.8,n.y)); alb*=1.-.3*uWet*(1.-vK.z); }`,
});
M.blockShadow = new THREE.ShaderMaterial({ uniforms: U, vertexShader: `vec3 transformedAt; ${BLOCKV} void main(){ vec3 a,b,c; vec4 k; block(a,b,c,k); gl_Position=projectionMatrix*modelViewMatrix*vec4(transformedAt,1.); }`, fragmentShader: '#include <packing>\nvoid main(){ gl_FragColor=packDepthToRGBA(gl_FragCoord.z); }' });
/** The one small shape: a cube, with cut corners near and without them far. */
const CUBE = [1, 0].map(cut => {
  const p = [], nn = [], id = {}, ix = []; for (let ax = 0; ax < 3; ax++) for (const s of [-1, 1]) for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { const v = [0, 0, 0], n = [0, 0, 0]; v[ax] = s; v[(ax + 1) % 3] = a; v[(ax + 2) % 3] = b; n[ax] = s; id[ax + v.join()] = p.length / 3; p.push(...v); nn.push(...n); }
  const tri = (a, b, c) => { const g = i => [p[i * 3] + nn[i * 3] * .1, p[i * 3 + 1] + nn[i * 3 + 1] * .1, p[i * 3 + 2] + nn[i * 3 + 2] * .1], A = g(a), B = g(b), C = g(c), u = B.map((x, i) => x - A[i]), v = C.map((x, i) => x - A[i]), k = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]; if (k[0] * (A[0] + B[0] + C[0]) + k[1] * (A[1] + B[1] + C[1]) + k[2] * (A[2] + B[2] + C[2]) > 0) ix.push(a, b, c); else ix.push(a, c, b); };
  for (let f = 0; f < 24; f += 4) { tri(f, f + 1, f + 2); tri(f, f + 2, f + 3); }
  if (cut) { for (let ax = 0; ax < 3; ax++) for (const s of [-1, 1]) for (const r of [-1, 1]) { const b = (ax + 1) % 3, c = (ax + 2) % 3, v = q => { const o = [0, 0, 0]; o[ax] = q; o[b] = s; o[c] = r; return o.join(); }; const [i, j, k, l] = [id[b + v(-1)], id[b + v(1)], id[c + v(1)], id[c + v(-1)]]; tri(i, j, k); tri(i, k, l); } for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) { const v = [x, y, z].join(); tri(id[0 + v], id[1 + v], id[2 + v]); } }
  return { p: new THREE.Float32BufferAttribute(p, 3), n: new THREE.Float32BufferAttribute(nn, 3), b: new THREE.Float32BufferAttribute(Array(24).fill(cut), 1), i: ix };
});
/** Blocks sorted into squares, each drawn with one call. `list` is twelve numbers to a block, the biggest first. */
function blockGroup(list, SQUARE = 24) {
  const by = new Map(); for (let o = 0; o < list.length; o += 12) { const k = Math.floor(list[o] / SQUARE) + ',' + Math.floor(list[o + 2] / SQUARE); let l = by.get(k); if (!l) by.set(k, l = []); l.push(o); }
  return [...by.values()].map(l => { const a = new Float32Array(l.length * 12), lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; let some = 0, few = 0; l.forEach((o, i) => { a.set(list.subarray(o, o + 12), i * 12); const h = [a[i * 12 + 4], a[i * 12 + 5], a[i * 12 + 6]], r = list[o + 3] ? Math.max(...h) : 0; for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k], list[o + k] - Math.max(h[k], r)); hi[k] = Math.max(hi[k], list[o + k] + Math.max(h[k], r)); } h.sort((x, y) => y - x); if (h[0] * h[1] > .035) some = i + 1; if (h[0] * h[1] > .5) few = i + 1; });
    const ib = new THREE.InstancedInterleavedBuffer(a, 12), geo = CUBE.map(c => { const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', c.p); g.setAttribute('normal', c.n); g.setAttribute('bev', c.b); g.setIndex(c.i); ['iP', 'iS', 'iC'].forEach((n, k) => g.setAttribute(n, new THREE.InterleavedBufferAttribute(ib, 4, k * 4))); g.instanceCount = l.length; const m = lo.map((x, k) => (x + hi[k]) / 2); g.boundingSphere = new THREE.Sphere(new Vector3(...m), Math.hypot(...lo.map((x, k) => (hi[k] - x) / 2)) + .3); return g; });
    const mesh = new THREE.Mesh(geo[1], M.block); mesh.castShadow = mesh.receiveShadow = true; mesh.customDepthMaterial = M.blockShadow; return { mesh, geo, a, all: l.length, some, few, lo, hi, boxes: null }; });
}

/** Someone else's material, lit by our sun and seen through our air: for the climber, whose cloth and skin are painted by their own shaders. */
function dress(m) {
  if (m.userData.dressed || !m.isMeshStandardMaterial) return m; m.userData.dressed = true; const was = m.onBeforeCompile, key = m.customProgramCacheKey();
  m.onBeforeCompile = (s, r) => { was?.call(m, s, r); Object.assign(s.uniforms, U);
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 vW;').replace('#include <fog_vertex>', 'vW=(modelMatrix*vec4(transformed,1.)).xyz;');
    let f = s.fragmentShader.replace('#include <shadowmap_pars_fragment>', '#include <shadowmap_pars_fragment>\n' + AIR + NOISE.replace(/\bvn\(/g, 'vnE(').replace(/\bh21\(/g, 'h21E(').replace(/\bfb\(/g, 'fbE(') + LIT);
    const cut = f.indexOf('#include <lights_physical_fragment>'), end = f.indexOf('#include <opaque_fragment>'); f = f.slice(0, cut) + `{ vec3 wn=inverseTransformDirection(normal,viewMatrix); outgoingLight0=lit(diffuseColor.rgb,wn,1.,0.,clamp(.75-roughnessFactor,0.,.8)*.6)+totalEmissiveRadiance; }\ngl_FragColor=vec4(max(through(outgoingLight0,vW),0.),1.);\n}`;
    s.fragmentShader = f.replace('void main() {', 'vec3 outgoingLight0; void main() {'); };
  m.customProgramCacheKey = () => 'dressed' + key; m.needsUpdate = true; return m;
}

/** Positions, colours and glow from the generator, with normals that crease only at sharp edges. */
function geom7(a, crease = .55) {
  const n = a.length / 7, pos = new Float32Array(n * 3), col = new Float32Array(n * 3), gl = new Float32Array(n), nor = new Float32Array(n * 3), fn = new Float32Array(n), map = new Map(), ids = new Int32Array(n);
  for (let i = 0; i < n; i++) { const o = i * 7; for (let k = 0; k < 3; k++) { pos[i * 3 + k] = a[o + k]; col[i * 3 + k] = a[o + 3 + k]; } gl[i] = a[o + 6]; }
  for (let t = 0; t < n; t += 3) { const p = t * 3, ax = pos[p + 3] - pos[p], ay = pos[p + 4] - pos[p + 1], az = pos[p + 5] - pos[p + 2], bx = pos[p + 6] - pos[p], by = pos[p + 7] - pos[p + 1], bz = pos[p + 8] - pos[p + 2]; const x = ay * bz - az * by, y = az * bx - ax * bz, z = ax * by - ay * bx; for (let k = 0; k < 3; k++) { nor[p + k * 3] = x; nor[p + k * 3 + 1] = y; nor[p + k * 3 + 2] = z; } fn[t] = fn[t + 1] = fn[t + 2] = Math.hypot(x, y, z) || 1; }
  const key = i => Math.round(pos[i * 3] * 500) * 73856093 ^ Math.round(pos[i * 3 + 1] * 500) * 19349663 ^ Math.round(pos[i * 3 + 2] * 500) * 83492791;
  for (let i = 0; i < n; i++) { const k = key(i); let l = map.get(k); if (!l) map.set(k, l = []); l.push(i); ids[i] = k; }
  const out = new Float32Array(n * 3);
  for (const l of map.values()) for (const i of l) { const fx = nor[i * 3] / fn[i], fy = nor[i * 3 + 1] / fn[i], fz = nor[i * 3 + 2] / fn[i]; let x = 0, y = 0, z = 0; for (const j of l) { let d = (nor[j * 3] * fx + nor[j * 3 + 1] * fy + nor[j * 3 + 2] * fz) / fn[j]; const s = d < 0 ? -1 : 1; if (d * s > crease) { x += nor[j * 3] * s; y += nor[j * 3 + 1] * s; z += nor[j * 3 + 2] * s; } } const q = Math.hypot(x, y, z) || 1; out[i * 3] = x / q; out[i * 3 + 1] = y / q; out[i * 3 + 2] = z / q; }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(pos, 3)); g.setAttribute('normal', new THREE.BufferAttribute(out, 3)); g.setAttribute('color3', new THREE.BufferAttribute(col, 3)); g.setAttribute('glow', new THREE.BufferAttribute(gl, 1)); g.computeBoundingSphere(); return g;
}
function geomLeaf(a) { const b = new THREE.InterleavedBuffer(a, 12), g = new THREE.BufferGeometry(), t = (n, c, o) => g.setAttribute(n, new THREE.InterleavedBufferAttribute(b, c, o)); t('position', 3, 0); t('normal', 3, 3); t('uv', 2, 6); t('aC', 4, 8); g.computeBoundingBox(); g.computeBoundingSphere(); return g; }

/* ---- The leaf atlas, drawn once with a brush. Red is light and shade, green says how much of the plant's own colour to use. ---- */
function drawLeaves(aniso) {
  const S = 512, c = document.createElement('canvas'); c.width = c.height = S * 4; const x = c.getContext('2d'); let sd = 7; const r = (a = 0, b = 1) => { sd = (sd * 16807) % 2147483647; return a + (b - a) * (sd / 2147483647); };
  const ink = (l, g = 1) => `rgb(${Math.round(255 * l)},${Math.round(255 * g)},0)`;
  const leaf = (px, py, a, len, w, l, g = 1) => { x.save(); x.translate(px, py); x.rotate(a); const gr = x.createLinearGradient(0, -w, 0, w); gr.addColorStop(0, ink(Math.min(1, l * 1.18), g)); gr.addColorStop(.48, ink(l, g)); gr.addColorStop(.52, ink(l * .72, g)); gr.addColorStop(1, ink(l * .88, g)); x.fillStyle = gr; x.beginPath(); x.moveTo(0, 0); x.bezierCurveTo(len * .3, -w, len * .75, -w * .8, len, 0); x.bezierCurveTo(len * .75, w * .8, len * .3, w, 0, 0); x.fill(); x.restore(); };
  const stem = (p, w, l = .4, g = 1) => { x.strokeStyle = ink(l, g); x.lineWidth = w; x.lineCap = 'round'; x.beginPath(); p.forEach(([a, b], i) => i ? x.lineTo(a, b) : x.moveTo(a, b)); x.stroke(); };
  const tiles = [
    () => { for (let k = 0; k < 7; k++) { const a = r(0, 6.28), d = r(60, 200); stem([[256, 256], [256 + Math.cos(a) * d, 256 + Math.sin(a) * d]], 5, .3); } for (let i = 0; i < 95; i++) { const a = r(0, 6.28), d = 195 * Math.sqrt(r()); leaf(256 + Math.cos(a) * d, 256 + Math.sin(a) * d, a + r(-1.2, 1.2), r(46, 72), r(15, 23), r(.42, .8)); } },
    () => { for (let i = 0; i < 135; i++) { const a = r(0, 6.28), d = 212 * Math.sqrt(r()); leaf(256 + Math.cos(a) * d, 256 + Math.sin(a) * d, r(0, 6.28), r(26, 40), r(10, 15), r(.45, .88)); } },
    () => { for (let k = 0; k < 13; k++) { const a = r(0, 6.28), d = r(0, 125), cx = 256 + Math.cos(a) * d, cy = 256 + Math.sin(a) * d, l0 = r(.42, .75); for (let i = 0; i < 46; i++) { const b = r(0, 6.28), l = r(70, 118); x.strokeStyle = ink(l0 * r(.75, 1.25)); x.lineWidth = r(3, 5); x.beginPath(); x.moveTo(cx, cy); x.lineTo(cx + Math.cos(b) * l, cy + Math.sin(b) * l); x.stroke(); } } },
    () => { stem([[256, 505], [256, 30]], 9, .3); for (let i = 0; i < 26; i++) { const t = i / 26, y = 495 - t * 460; for (const s of [-1, 1]) { const w = (1 - t * .82) * 205 + 16, a = -.62 + r(-.1, .1), ex = 256 + s * Math.cos(a) * w, ey = y + Math.sin(a) * w; stem([[256, y], [ex, ey]], 4, .32); const n = Math.floor(w / 6.5); for (let k = 0; k < n; k++) { const u = k / n, px = 256 + (ex - 256) * u, py = y + (ey - y) * u; for (const q of [-1, 1]) { x.strokeStyle = ink(r(.4, .82)); x.lineWidth = r(3.4, 5.4); x.beginPath(); x.moveTo(px, py); const an = Math.atan2(ey - y, ex - 256) + q * r(.5, 1.1), l = r(20, 32); x.lineTo(px + Math.cos(an) * l, py + Math.sin(an) * l); x.stroke(); } } } } },
    () => { stem([[256, 510], [256, 5]], 10, .5); for (let i = 0; i < 48; i++) { const t = i / 48, y = 505 - t * 490, w = 235 * Math.sin(Math.min(1, t * 1.5 + .28) * Math.PI * .5) * (1 - t * .35); for (const s of [-1, 1]) leaf(256, y, s > 0 ? -.72 : Math.PI + .72, w, 8.5, r(.42, .8)); } },
    () => { for (let k = 0; k < 6; k++) { const bx = 60 + k * 78, w = r(-22, 22); stem([[bx, 0], [bx + w * .5, 250], [bx + w, 505]], 3, .45); for (let i = 0; i < 26; i++) { const t = i / 26; leaf(bx + w * t, t * 490, Math.PI / 2 + (i % 2 ? -.5 : .5) + r(-.2, .2), r(42, 66), r(6, 9), r(.45, .85)); } } },
    () => { for (let k = 0; k < 9; k++) { const a = r(0, 6.28), l = r(120, 215); const ex = 256 + Math.cos(a) * l, ey = 256 + Math.sin(a) * l; stem([[256, 256], [ex, ey]], 4, .3); for (let i = 0; i < 13; i++) { const u = .15 + i / 15, px = 256 + (ex - 256) * u, py = 256 + (ey - 256) * u; for (const s of [-1, 1]) { const b = a + s * 1.25, m = 50 * (1.1 - u * .5); for (let q = 0; q < 6; q++) { x.fillStyle = ink(r(.45, .85)); x.beginPath(); x.ellipse(px + Math.cos(b) * m * (q + 1) / 6, py + Math.sin(b) * m * (q + 1) / 6, 9, 5, b + 1.4, 0, 7); x.fill(); } } } } },
    () => { stem([[256, 510], [256, 10]], 7, .4); for (let i = 0; i < 25; i++) { const t = i / 25, y = 500 - t * 485, w = 225 * Math.pow(1 - t, .75) + 8; for (const s of [-1, 1]) { const a = s > 0 ? -.35 : Math.PI + .35; stem([[256, y], [256 + Math.cos(a) * w, y + Math.sin(a) * w]], 3, .4); const n = Math.floor(w / 12); for (let k = 1; k < n; k++) { const u = k / n; for (const q of [-1, 1]) leaf(256 + Math.cos(a) * w * u, y + Math.sin(a) * w * u, a + q * 1.15, 24 * (1.15 - u * .7), 7, r(.45, .85)); } } } },
    () => { for (let k = 0; k < 24; k++) { const bx = r(90, 420), l = r(300, 495), w = r(-65, 65); x.strokeStyle = ink(r(.45, .85)); x.lineWidth = r(6, 11); x.beginPath(); x.moveTo(bx, 512); x.quadraticCurveTo(bx + w * .2, 512 - l * .6, bx + w, 512 - l); x.stroke(); if (k % 4 === 0) { stem([[bx, 512], [bx + 8, 90]], 5, .5); x.fillStyle = ink(.34, 1); x.beginPath(); x.roundRect(bx - 4, 40, 25, 105, 12); x.fill(); } } },
    () => { for (let k = 0; k < 40; k++) { const a = r(-.9, .9); leaf(256 + r(-120, 120), 512, -Math.PI / 2 + a, r(110, 240), r(7, 12), r(.4, .8), 0); } for (let k = 0; k < 10; k++) { const px = r(70, 440), py = r(50, 250); stem([[256 + (px - 256) * .5, 512], [px, py]], 4, .5, 0); for (let i = 0; i < 11; i++) leaf(px, py, i * .571, r(30, 38), 10, r(.72, 1), 1); x.fillStyle = ink(.62, .55); x.beginPath(); x.arc(px, py, 10, 0, 7); x.fill(); } },
    () => { for (let k = 0; k < 40; k++) leaf(256 + r(-120, 120), 512, -Math.PI / 2 + r(-.8, .8), r(130, 260), r(8, 14), r(.4, .8), 0); for (let k = 0; k < 7; k++) { const bx = 85 + k * 57, top = r(25, 140); stem([[256 + (bx - 256) * .6, 512], [bx, top]], 5, .5, 0); for (let i = 0; i < 34; i++) { const t = i / 34; x.fillStyle = ink(r(.6, 1), 1); x.beginPath(); x.ellipse(bx + r(-1, 1) * (6 + t * 15), top + t * 190, 9, 12, r(-.5, .5), 0, 7); x.fill(); } } },
    () => { for (let k = 0; k < 60; k++) { const px = 256 + r(-215, 215), top = r(40, 230) + Math.abs(px - 256) * .5; stem([[256 + (px - 256) * .45, 512], [px, top]], 4, r(.3, .5), .25); for (let i = 0; i < 13; i++) { x.fillStyle = ink(r(.5, 1), i < 9 ? 1 : .2); x.beginPath(); x.ellipse(px + r(-10, 10), top + i * 12, 7, 9, 0, 0, 7); x.fill(); } } },
    () => { for (let k = 0; k < 64; k++) { const w = r(-215, 215), l = r(180, 480); x.strokeStyle = ink(r(.5, 1)); x.lineWidth = r(3, 6.5); x.beginPath(); x.moveTo(256 + w * .22, 512); x.quadraticCurveTo(256 + w * .4, 512 - l * .75, 256 + w, 512 - l); x.stroke(); } },
    () => { const go = (px, py, a, l, w, d) => { const ex = px + Math.cos(a) * l, ey = py + Math.sin(a) * l; stem([[px, py], [ex, ey]], w, r(.45, .8)); if (d) for (let i = 0; i < 3; i++) go(px + (ex - px) * r(.4, 1), py + (ey - py) * r(.4, 1), a + r(-.8, .8), l * .62, w * .62, d - 1); }; go(256, 512, -Math.PI / 2, 190, 13, 4); },
    () => { for (let i = 0; i < 40; i++) { const a = r(0, 6.28), d = 175 * Math.sqrt(r()); leaf(256 + Math.cos(a) * d, 256 + Math.sin(a) * d, a + r(-1, 1), r(82, 120), r(27, 38), r(.42, .82)); } },
    () => { for (let k = 0; k < 9; k++) { const bx = r(80, 430), top = r(20, 180); stem([[256 + (bx - 256) * .5, 512], [bx, top]], 5, .5, 0); for (let i = 0; i < 9; i++) leaf(256 + (bx - 256) * (.5 + i * .055), 512 - (512 - top) * i / 9, (i % 2 ? -.5 : Math.PI + .5), r(40, 80), 11, r(.4, .75), 0); for (let i = 0; i < 26; i++) { const a = r(0, 6.28), d = 34 * Math.sqrt(r()); x.fillStyle = ink(r(.65, 1), 1); x.beginPath(); x.arc(bx + Math.cos(a) * d * 1.3, top + Math.sin(a) * d * .8, 8, 0, 7); x.fill(); } } },
  ];
  tiles.forEach((f, i) => { x.save(); x.translate(i % 4 * S, Math.floor(i / 4) * S); x.beginPath(); x.rect(6, 0, S - 12, S - (i === 5 ? 0 : 0)); x.clip(); f(); x.restore(); });
  const t = new THREE.CanvasTexture(c); t.anisotropy = aniso; t.generateMipmaps = true; t.minFilter = THREE.LinearMipmapLinearFilter; t.colorSpace = THREE.NoColorSpace; t.premultiplyAlpha = false; return t;
}

/* ---- Far trees are photographs of the near ones, turned to face you ---- */
const farQuad = (() => { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute([-1, 0, 0, 1, 0, 0, 1, 1, 0, -1, 0, 0, 1, 1, 0, -1, 1, 0], 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(Array(6).fill([0, 1, 0]).flat(), 3)); return g; })();
const FARV = /* glsl */`vec3 ip=(modelMatrix*instanceMatrix*vec4(0.,0.,0.,1.)).xyz; float sc=length(instanceMatrix[1].xyz); vec3 rt=normalize(vec3(viewMatrix[0][0],0.,viewMatrix[2][0])); vP=vec2(position.x,position.y); vec3 w=ip+rt*position.x*uBox.x*sc+vec3(0.,uBox.z+position.y*uBox.y,0.)*sc;`;
function photograph(R, geo) {
  geo.computeBoundingBox(); const b = geo.boundingBox, w = Math.max(-b.min.x, b.max.x, -b.min.z, b.max.z) * 1.02, h = b.max.y - Math.max(-.3, b.min.y), y0 = Math.max(-.3, b.min.y), box = { value: new Vector3(w, h, y0) };
  const rt = new THREE.WebGLRenderTarget(192, 384, { generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter, samples: 4, colorSpace: THREE.NoColorSpace });
  const cam = new THREE.OrthographicCamera(-w, w, y0 + h, y0, -60, 60); const s = new THREE.Scene(), m = new THREE.Mesh(geo, new THREE.ShaderMaterial({ side: 2, uniforms: { uLeaf: U.uLeaf }, vertexShader: 'attribute vec4 aC; varying vec4 vC; varying vec2 vU; void main(){ vU=uv; vC=vec4(aC.rgb,clamp(length(position.xz)*.16+position.y*.03+.25,0.,1.)); gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.); }', fragmentShader: 'varying vec4 vC; varying vec2 vU; uniform sampler2D uLeaf; void main(){ vec3 c=vC.rgb; if(vU.x>=0.){ vec4 t=texture2D(uLeaf,vU); if(t.a<.35) discard; c=mix(vec3(.1,.17,.045),vC.rgb,t.g)*t.r*1.5*(.5+vC.a*.6); } else c*=.8; gl_FragColor=vec4(sqrt(c),1.); }' })); m.frustumCulled = false; s.add(m);
  const a = geo.attributes.aC, mean = [0, 0, 0]; let n = 0; for (let i = 0; i < a.count; i += 7) if (geo.attributes.uv.getX(i) >= 0) { mean[0] += a.getX(i); mean[1] += a.getY(i); mean[2] += a.getZ(i); n++; } const cc = new Color(...mean.map(v => Math.sqrt(v / (n || 1) * .8)));
  const old = R.getRenderTarget(), oc = R.getClearColor(new Color()), oa = R.getClearAlpha(), sh = R.shadowMap.autoUpdate; R.shadowMap.autoUpdate = false; R.setRenderTarget(rt); R.setClearColor(cc, 0); R.clear(); R.render(s, cam); R.setRenderTarget(old); R.setClearColor(oc, oa); R.shadowMap.autoUpdate = sh; m.material.dispose();
  const u = { uPic: { value: rt.texture }, uBox: box };
  const mat = matter('far', { side: 2, cover: true, u, head: 'uniform vec3 uBox; varying vec2 vP; varying vec3 vR; varying float vT;', vert: `{ ${FARV} vR=rt; vT=fract(sin(dot(floor(ip.xz*3.),vec2(12.9,78.2)))*43758.5); mat3 im=mat3(instanceMatrix); transformed=transpose(im)*(w-ip)/dot(im[0],im[0]); }`, fhead: 'uniform sampler2D uPic; varying vec2 vP; varying vec3 vR; varying float vT;',
    surf: `{ vec4 t=texture2D(uPic,vec2(vP.x*.5+.5,vP.y)); float a=(t.a-.3)/max(fwidth(t.a),.0001)+.5; if(a<.08) discard; alpha=clamp(a,0.,1.); alb=t.rgb*t.rgb/max(t.a,.5)*(.78+.44*vT)*vec3(1.+.14*(fract(vT*7.)-.5),1.,1.-.1*fract(vT*7.)); vec3 f=normalize(vec3(cameraPosition.x-vW.x,0.,cameraPosition.z-vW.z)); n=normalize(vR*vP.x*1.1+vec3(0.,vP.y*1.5-.45,0.)+f*.75); thin=.5; ao=.55+.45*vP.y; alb=mix(alb,vec3(.8,.85,.9),uFrost*.5*smoothstep(.2,.8,n.y)); }` });
  const shade = new THREE.ShaderMaterial({ side: 2, uniforms: { ...U, ...u }, vertexShader: `uniform vec3 uBox; varying vec2 vP; void main(){ ${FARV} gl_Position=projectionMatrix*viewMatrix*vec4(w,1.); }`, fragmentShader: '#include <packing>\nuniform sampler2D uPic; varying vec2 vP; void main(){ if(texture2D(uPic,vec2(vP.x*.5+.5,vP.y)).a<.35) discard; gl_FragColor=packDepthToRGBA(gl_FragCoord.z); }' });
  return { mat, shade, free() { rt.dispose(); mat.dispose(); shade.dispose(); } };
}

/* ---- Grass: blades wrap round the walker and read their height, colour and thickness from a small map of the ground ---- */
const MAP_V = /* glsl */`uniform sampler2D uPatchA,uPatchB; uniform vec4 uPatch;
vec4 cellOf(vec2 p,out vec2 f){ vec2 q=(p-uPatch.xy)/uPatch.z; vec2 i=floor(q); f=q-i; return vec4(i,i+1.); }
vec4 tri(sampler2D t,vec4 c,vec2 f){ ivec2 a=ivec2(c.xy); vec4 u=texelFetch(t,a+ivec2(1,0),0),v=texelFetch(t,a+ivec2(0,1),0);
  if(f.x+f.y<1.){ vec4 o=texelFetch(t,a,0); return o+f.x*(u-o)+f.y*(v-o); } vec4 o=texelFetch(t,a+1,0); return o+(1.-f.x)*(v-o)+(1.-f.y)*(u-o); }`;
function makeGrass(count, span, tall, wide, hole) {
  const g = new THREE.InstancedBufferGeometry(), y = [0, .3, .62], w = [1, .86, .56], p = []; y.forEach((v, i) => p.push(-w[i], v, 0, w[i], v, 0)); p.push(0, 1, 0);
  g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(Array(7).fill([0, 1, 0]).flat(), 3)); g.setIndex([0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4, 4, 5, 6]);
  const r = new Float32Array(count * 4); for (let i = 0; i < r.length; i++) r[i] = Math.random(); g.setAttribute('off', new THREE.InstancedBufferAttribute(r, 4)); g.instanceCount = count;
  const m = matter('grass', { side: 2, u: { uSpan: { value: new Vector4(span, tall, wide, hole) } },
    head: `attribute vec4 off; varying vec3 vC,vN; varying float vY; uniform vec4 uSpan; uniform float uTime,uGust,uSize; uniform vec2 uWind,uOrg; uniform vec3 uMe; ${MAP_V}`,
    vert: /* glsl */`{ float L=uSpan.x; vec2 b=off.xy*L-mod(uOrg,L); vec2 p=b+L*floor((uMe.xz-b)/L+.5); vec2 f; vec4 c=cellOf(p,f); vC=vec3(0.); vN=vec3(0.,1.,0.); vY=position.y; transformed=vec3(p.x,-9000.,p.y);
      if(c.x>=0.&&c.y>=0.&&c.z<uPatch.w&&c.w<uPatch.w){ vec4 A=tri(uPatchA,c,f),B=tri(uPatchB,c,f); float rr=distance(p,uMe.xz);
        float d=A.y*smoothstep(L*.5,L*.36,rr)*smoothstep(uSpan.w*.55,uSpan.w+.01,rr); float keep=smoothstep(off.z-.1,off.z+.1,d*1.55);
        if(keep>.02){ float cl=fract(sin(dot(floor(p/1.7),vec2(12.9,78.2)))*43758.5); float h=uSpan.y*B.w*(.5+off.w*.75)*(.75+.5*cl)*keep; float an=off.z*43.+cl*2.; vec2 s=vec2(cos(an),sin(an)); float y=position.y;
          float front=dot(p,uWind)*.11-uTime*2.2; float gu=uGust*(.5+.5*sin(front)+.35*sin(front*2.3+cl*5.)); vec2 bend=uWind*gu*.75+vec2(s.y,-s.x)*(.2+.55*off.w)+vec2(sin(uTime*3.+off.w*40.),cos(uTime*2.6+off.z*50.))*.07*uGust;
          vec2 a=p-uMe.xz; float q=length(a); bend+=a/max(q,.05)*smoothstep(.9*uSize,.1,q)*1.5; float bl=min(length(bend),1.5);
          vec2 o=p+s*position.x*uSpan.z*(.7+.6*off.w)*keep+bend*h*y*y; transformed=vec3(o.x,A.x-.04+h*y*(1.-.3*bl*y),o.y);
          float dry=smoothstep(.62,1.,off.w*.55+cl*.6); vC=B.rgb*mix(vec3(1.05,1.1,.95),vec3(1.7,1.4,1.),dry)*(.75+.55*fract(off.w*91.)); vN=normalize(vec3(A.z,1.,A.w)*1.4+vec3(s.y,.2,-s.x)*.55*(off.z>.5?1.:-1.)+vec3(s.x,0.,s.y)*position.x*.5); } } }`,
    fhead: 'varying vec3 vC,vN; varying float vY;', surf: '{ n=normalize(vN); alb=vC*mix(.4,1.55,vY); ao=mix(.3,1.05,vY); thin=.9*vY; gloss=.1*vY+uWet*.25; alb=mix(alb,vec3(.8,.85,.9),uFrost*.7*vY); }' });
  const o = new THREE.Mesh(g, m); o.frustumCulled = false; o.receiveShadow = true; return o;
}

/* ---- Sky ---- */
const skyMat = new THREE.ShaderMaterial({
  uniforms: U, side: 1, depthWrite: false, depthTest: false,
  vertexShader: 'varying vec3 vD; void main(){vD=position;vec4 p=projectionMatrix*vec4(mat3(viewMatrix)*position,1.);gl_Position=p.xyww;}',
  fragmentShader: /* glsl */`varying vec3 vD; ${AIR} ${NOISE} uniform vec3 uMoon; uniform float uStars,uBow;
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
  vec3 wave(vec2 p,float s){ vec4 a=texture(uTex,vec3(p/7.+uTime*vec2(.018,.011)*s,4.)),b=texture(uTex,vec3(p.yx/2.7-uTime*vec2(.03,.022)*s,4.)),c=texture(uTex,vec3(p/31.+uTime*.004,4.)); return vec3((a.xy-.5)*.9+(b.xy-.5)*.55+(c.xy-.5)*.8,a.b*.6+b.b*.4); }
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
  const H = THREE.HalfFloatType, rt = (w, h, o = {}) => new THREE.WebGLRenderTarget(w, h, { type: H, depthBuffer: false, ...o }); let a = [], k = 0, ao, b1, b2, b3, W = 0, Hh = 0;
  const uAO = { d: F(null), P: U.uProj, I: U.uIProj, px: { value: new Vector2() } }, uB = { t: F(null), px: { value: new Vector2() }, cut: F(0) }, uS = { t: F(null), d: F(null), s: { value: new Vector2() }, on: F(0) }, uC = { t: F(null), d: F(null), ao: F(null), b1: F(null), b2: F(null), rays: F(null), ex: F(1), P: U.uProj, time: U.uTime, under: F(0), soft: F(1), px: { value: new Vector2() }, tint: { value: new Vector3(1, 1, 1) } };
  const mAO = mk(uAO, `uniform sampler2D d; uniform mat4 P,I; uniform vec2 px; vec3 at(vec2 u){ vec4 p=I*vec4(vec3(u,texture2D(d,u).r)*2.-1.,1.); return p.xyz/p.w; } void main(){ float z=texture2D(d,vUv).r; if(z>.99999){ gl_FragColor=vec4(1.); return; } vec3 p=at(vUv); vec3 n=normalize(cross(dFdx(p),dFdy(p))); float r=clamp(-p.z*.035,.35,7.); float an=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))))*6.283; float o=0.; for(int i=0;i<12;i++){ float f=(float(i)+.5)/12.; float a=an+float(i)*2.4; vec2 uu=vUv+vec2(cos(a)*P[0][0],sin(a)*P[1][1])*r*sqrt(f)*.5/-p.z; vec3 v=at(uu)-p; float l=length(v); o+=max(0.,dot(v,n)/max(l,.001)-.08)*smoothstep(r*1.6,r*.4,l); } gl_FragColor=vec4(clamp(1.-o/12.*1.9,0.,1.)); }`);
  const mB = mk(uB, 'uniform sampler2D t; uniform vec2 px; uniform float cut; void main(){ vec3 c=vec3(0.); float w=0.; for(int i=-2;i<=2;i++) for(int j=-2;j<=2;j++){ float k=exp(-float(i*i+j*j)*.32); vec3 s=min(texture2D(t,vUv+vec2(float(i),float(j))*px).rgb,vec3(14.)); if(cut>0.){ float m=max(s.r,max(s.g,s.b)); s*=max(0.,m-cut)/max(m,.001); } c+=s*k; w+=k; } gl_FragColor=vec4(c/w,1.); }');
  const mS = mk(uS, 'uniform sampler2D t,d; uniform vec2 s; uniform float on; void main(){ vec3 c=vec3(0.); vec2 u=vUv,e=(s-vUv)/26.; float w=1.; u+=e*fract(sin(dot(gl_FragCoord.xy,vec2(12.9,78.2)))*43758.5); for(int i=0;i<26;i++){ if(u.x>0.&&u.x<1.&&u.y>0.&&u.y<1.) c+=step(.99999,texture2D(d,u).r)*min(texture2D(t,u).rgb,vec3(5.))*w; u+=e; w*=.95; } gl_FragColor=vec4(c/26.*on*smoothstep(1.1,.0,distance(vUv,s)),1.); }');
  const mC = mk(uC, `uniform sampler2D t,d,ao,b1,b2,rays; uniform float ex,time,under,soft; uniform vec2 px; uniform mat4 P; uniform vec3 tint;
    vec3 film(vec3 x){ x=mat3(.842479,.0423282,.0423756,.0784336,.878468,.0784336,.0792237,.0791661,.879142)*x; x=clamp((log2(max(x,1e-6))+12.47393)/16.5,0.,1.); vec3 a=x*x,b=a*a; x=15.5*b*a-40.14*b*x+31.96*b-6.868*a*x+.4298*a+.1191*x-.00232; float l=dot(x,vec3(.2126,.7152,.0722)); x=l+(pow(max(x,0.),vec3(1.22))*1.06-l)*1.16; x=mat3(1.19687,-.0528968,-.0529716,-.0980209,1.1519,-.0980434,-.0990297,-.0989612,1.15107)*x; return pow(max(x,0.),vec3(2.2)); }
    void main(){ vec2 u=vUv; if(under>.5) u+=vec2(sin(u.y*30.+time*2.),cos(u.x*26.+time*1.7))*.003; vec3 c=texture2D(t,u).rgb; float z=texture2D(d,u).r; float dist=P[3][2]/((z*2.-1.)+P[2][2])*-1.; if(soft>.5&&z<.99999){ float o=0.; for(int i=0;i<4;i++) o+=texture2D(ao,u+(vec2(float(i%2),float(i/2))-.5)*px*3.).r; c*=mix(1.,o*.25,smoothstep(700.,60.,abs(dist))); }
      c+=texture2D(b1,u).rgb*.12+texture2D(b2,u).rgb*.1+texture2D(rays,u).rgb*.42; if(under>.5) c=mix(c*vec3(.35,.75,.8),vec3(.01,.05,.06),.4); c*=ex*tint; vec2 q=vUv-.5; c*=1.-dot(q,q)*.5; c=film(c); c=mix(c*12.92,1.055*pow(max(c,0.),vec3(1./2.4))-.055,step(.0031308,c)); c+=(fract(sin(dot(gl_FragCoord.xy+fract(time)*61.,vec2(12.9898,78.233)))*43758.5453)-.5)/160.; gl_FragColor=vec4(c,1.); }`);
  const pass = (R, m, to) => { q.material = m; R.setRenderTarget(to); R.render(sc, cam); };
  return {
    uC, quality: 2,
    size(w, h) { W = Math.max(2, w | 0); Hh = Math.max(2, h | 0); [...a, ao, b1, b2, b3].forEach(t => t?.dispose()); a = [0, 1].map(() => { const t = rt(W, Hh, { depthBuffer: true, samples: this.quality > 0 ? 4 : 0 }); t.depthTexture = new THREE.DepthTexture(W, Hh, THREE.UnsignedIntType); return t; }); ao = rt(W >> 1, Hh >> 1, { type: THREE.UnsignedByteType }); b1 = rt(W >> 2, Hh >> 2); b2 = rt(W >> 4, Hh >> 4); b3 = rt(W >> 2, Hh >> 2); },
    draw(R, scene, cam3) {
      const t = a[k], p = a[k ^= 1]; U.uPrev.value = p.texture; U.uPrevD.value = p.depthTexture; U.uView.value.copy(cam3.matrixWorldInverse); U.uProj.value.copy(cam3.projectionMatrix); U.uIProj.value.copy(cam3.projectionMatrixInverse);
      R.setRenderTarget(t); R.render(scene, cam3); const auto = R.shadowMap.autoUpdate; R.shadowMap.autoUpdate = false; uC.t.value = t.texture; uC.d.value = t.depthTexture; uC.soft.value = this.quality > 1 ? 1 : 0; uC.px.value.set(1 / W, 1 / Hh);
      if (this.quality > 1) { uAO.d.value = t.depthTexture; pass(R, mAO, ao); } uC.ao.value = ao.texture;
      uB.t.value = t.texture; uB.cut.value = 1.1; uB.px.value.set(2 / W, 2 / Hh); pass(R, mB, b1); uB.cut.value = 0; uB.t.value = b1.texture; uB.px.value.set(6 / W, 6 / Hh); pass(R, mB, b2); uC.b1.value = b1.texture; uC.b2.value = b2.texture;
      const s = new Vector3().copy(U.uSun.value).multiplyScalar(500).add(cam3.position).project(cam3), f = new Vector3(); cam3.getWorldDirection(f); const fr = f.dot(U.uSun.value); uS.on.value = fr > .1 && this.quality > 0 ? Math.min(1, (fr - .1) * 2) * U.uDay.value * (1 - U.uCover.value * .6) : 0; uS.s.value.set(s.x * .5 + .5, s.y * .5 + .5); uS.t.value = t.texture; uS.d.value = t.depthTexture; pass(R, mS, b3); uC.rays.value = b3.texture;
      pass(R, mC, null); R.shadowMap.autoUpdate = auto;
    },
  };
})();
/* ---- A doorway onto somewhere else ---- */
function portalMat(d) {
  const c = a => new Color(a[0], a[1], a[2]);
  return new THREE.ShaderMaterial({
    side: 2, uniforms: { uTime: U.uTime, a: { value: c(d.sky) }, b: { value: c(d.hor) }, s: { value: c(d.sun) }, l: { value: c(d.land) }, f: { value: c(d.far) }, form: F(d.form), sd: F(Math.abs(d.x) % 97), day: U.uDay },
    vertexShader: 'varying vec3 vP,vE; void main(){vP=position;vE=(inverse(modelMatrix)*vec4(cameraPosition,1.)).xyz;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}',
    fragmentShader: /* glsl */`varying vec3 vP,vE; uniform vec3 a,b,s,l,f; uniform float form,uTime,sd,day; ${NOISE}
    float ridge(float x,float k){ float n=fb(vec2(x*2.2+k*13.+sd,k)); if(form==1.||form==11.||form==8.) return n*1.25-.08; if(form==2.||form==5.) return floor(n*6.)/6.; if(form==6.) return n*.4+.6*smoothstep(.45,.75,vn(vec2(x*8.+sd,k))); if(form==7.||form==4.) return n*.3; if(form==3.) return .3+.2*abs(sin(x*4.+n*2.)); return n*.7; }
    void main(){ vec3 d=normalize(vP-vE); float side=vE.z>0.?1.:-1.; float x=atan(d.x,abs(d.z))*side; float y=d.y; vec3 c=mix(b,a,1.-exp(-max(y,0.)*3.5)); float q=length(vec2(x-.18,y-.3)); c+=s*(smoothstep(.04,.035,q)*3.+exp(-q*6.)*.3); c=mix(c,vec3(.95),smoothstep(.52,.8,fb(vec2(x*3.+uTime*.01,y*9.)))*.5*smoothstep(.02,.2,y));
      for(int k=0;k<4;k++){ float fk=float(k); float hh=ridge(x*(1.+fk*.35),fk+1.)*(.3-fk*.05)-.05-fk*.07; vec3 g=mix(mix(f*.6,l,fk*.33),b,.72-fk*.22); c=mix(c,g*(.75+.35*fb(vec2(x*26.,y*26.))),smoothstep(0.,.004,hh-y)); }
      gl_FragColor=vec4(c*(.25+.9*day),1.); }`,
  });
}
const beamMat = (c, o) => new THREE.ShaderMaterial({ transparent: true, depthWrite: false, side: 2, blending: 2, uniforms: { c: { value: new Color(c) }, o: { value: o } }, vertexShader: 'varying vec2 u;void main(){u=uv;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}', fragmentShader: 'varying vec2 u;uniform vec3 c;uniform float o;void main(){gl_FragColor=vec4(c,o*pow(1.-u.y,1.5));}' });
/** Smoke or spray: soft round puffs that rise, spread and drift. */
const newPuff = () => new THREE.ShaderMaterial({ uniforms: { ...U, c: K(), o: F(.5), px: F(800) }, transparent: true, depthWrite: false, vertexShader: 'attribute vec2 s; varying float a; uniform float px; void main(){ a=s.y; vec4 v=modelViewMatrix*vec4(position,1.); gl_Position=projectionMatrix*v; gl_PointSize=min(400.,s.x*px/-v.z); }', fragmentShader: `varying float a; uniform vec3 c,uAmbU,uLit; uniform float o; void main(){ vec2 p=gl_PointCoord-.5; float r=length(p)*2.; if(r>1.) discard; gl_FragColor=vec4(c*(uAmbU*.7+uLit*(.35-.3*p.y)),a*o*(1.-r*r)*(1.-r*r)); }` });

const puffMat = newPuff();
