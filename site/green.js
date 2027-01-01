// Plants: their leaves, drawn by the generator; how each one is told apart from its kind, and moves; and the pictures that stand for them far off.

/* ---- Sheets of leaves. Every kind of plant has one of its own (spray.rs draws it), a layer of one texture, lent for as long as something near wears it.
   Two bytes to a texel: tint, light, cover. A plant seen only from afar has its sheet from a quarter size down, for the one moment its picture is taken. ---- */
const sheets = (() => {
  const SIZE = 512, MOST = 48, held = new Map(), tex = new THREE.DataArrayTexture(null, 1, 1, 1); let gl, card, free, ready;
  const open = () => {
    if (ready) return;
    gl = R.getContext(); card = gl.createTexture(); free = Array.from({ length: MOST }, (_, i) => MOST - 1 - i); R.state.bindTexture(gl.TEXTURE_2D_ARRAY, card); gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 10, gl.RGB565, SIZE, SIZE, MOST);
    const set = (k, v) => gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v), sharp = gl.getExtension('EXT_texture_filter_anisotropic'); set(gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); set(gl.TEXTURE_MAG_FILTER, gl.LINEAR); set(gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); set(gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE); if (sharp) set(sharp.TEXTURE_MAX_ANISOTROPY_EXT, min(4, R.capabilities.getMaxAnisotropy()));
    Object.assign(R.properties.get(tex), { __webglTexture: card, __webglInit: true, __version: tex.version }); U.uLeaf.value = tex; ready = true;
  };
  const fill = (layer, px, first) => { let o = px.byteOffset; R.state.bindTexture(gl.TEXTURE_2D_ARRAY, card); for (const [k, v] of [[gl.UNPACK_FLIP_Y_WEBGL, false], [gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false], [gl.UNPACK_ALIGNMENT, 2]]) gl.pixelStorei(k, v); for (let l = first, n = SIZE >> first; n; n >>= 1, l++) { gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, l, 0, 0, layer, n, n, 1, gl.RGB, gl.UNSIGNED_SHORT_5_6_5, new Uint16Array(px.buffer, o, n * n)); o += n * n * 2; } };
  /** A layer nobody is wearing; failing that, somebody else's. */
  const spare = () => { if (free.length) return free.pop(); let q = null; for (const e of held.values()) if (e.layer >= 0 && e.uses <= 0 && (!q || e.at < q.at)) q = e; if (q) { const l = q.layer; held.delete(q.k); q.layer = -1; return l; } return [...held.values()].find(e => e.layer >= 0).layer; };
  const fetch_ = (e, i, j, slot, kin, first, far) => { e.first = first; return e.ready = Gen.from(far).ask('leaves', i, j, slot, kin, first).then(r => { if (e.layer < 0) e.layer = spare(); if (!held.has(e.k)) held.set(e.k, e); fill(e.layer, r.px, first); }); };
  return {
    open, count: () => held.size,
    /** The sheet of a kind, at full size if it is to be seen near; `far` is how far off it is wanted. Wait for `ready`; if it has lost its layer since, ask again. */
    of(i, j, slot, kin, near, far = 0) { open(); const k = `${i},${j},${slot},${kin}`; let e = held.get(k); if (!e) held.set(k, e = { k, layer: -1, uses: 0, first: 9 }); e.at = time; const first = near ? 0 : 2; if (e.first > first) fetch_(e, i, j, slot, kin, first, far); return e; },
  };
})();

/* ---- One plant and the next. A few are grown of each kind; `own` (a random number, age, how the wind has bent it, its sheet) then makes one of each:
   every limb is swung about where it joins the stem, made longer or shorter, let droop, or lost; the whole leans, and is of its own colour. ---- */
const TELL = /* glsl */`vec2 leaning(vec3 o){ return (fract(o.x*vec2(57.,91.))-.5)*.13+vec2(.82,.57)*o.z*.2; }
vec3 tinge(vec3 c,vec3 o){ float r=o.x; return c*(.76+.46*r)*mix(vec3(.93,1.,1.06),vec3(1.12,1.,.84),clamp(fract(r*7.)*.75+(o.y-.5)*.5,0.,1.)); }`;
/** The same for those who ask where it is: how far a plant leans for each metre up. */
const leanOf = (r, wind) => [((r * 57 % 1) - .5) * .13 + .82 * wind * .2, ((r * 91 % 1) - .5) * .13 + .57 * wind * .2];
const GROWN = /* glsl */`attribute vec4 aC,aD,aP,own; ${TELL}
vec3 grown(vec3 p,inout vec3 n){ if(aP.w<.01) return p; vec3 b=aP.xyz*${REACH}.,d=p-b; vec4 h=fract(sin((aP.w+own.x*3.)*vec4(127.1,311.7,74.7,269.5))*4375.85); float a=(h.x-.5)*1.4,c=cos(a),s=sin(a); d.xz=mat2(c,s,-s,c)*d.xz; n.xz=mat2(c,s,-s,c)*n.xz; d*=h.w<.02+.1*own.y*own.y?0.:mix(.82,1.18,h.y); d.y+=(h.z-.5)*.36*length(d.xz); return b+d; }`;
/** Wind moves a plant as one gust front crossing the country, then flutters its leaves. */
const SWAYV = /* glsl */`{ vN=normal; vec3 q=grown(position,vN); vU=uv; vO=q; vOwn=own; mat3 im=mat3(instanceMatrix); float s2=dot(im[1],im[1]); vec3 ip=(modelMatrix*instanceMatrix*vec4(0.,0.,0.,1.)).xyz; vN=normalize(im*vN); float r=own.x;
    vC=vec4(tinge(aC.rgb*aC.rgb,own.xyz),clamp(length(q.xz)*.16+q.y*.03+.25,0.,1.)); vD=vec4(aD.rgb*aD.rgb,aD.a); vec3 w=vec3(0.);
    if(own.w>-.5){ float h=q.y*sqrt(s2); float front=dot(ip.xz,uWind)*.035-uTime*1.3; float g=uGust*(.45+.55*sin(front)+.3*sin(front*2.7+r*3.)); vec2 d=uWind*g*h*h*.0032+leaning(own.xyz)*h; d+=vec2(sin(uTime*2.1+r*6.),cos(uTime*1.7+r*9.))*uGust*h*.006;
      float fl=aC.a*uGust*.11; w=vec3(d.x,0.,d.y)+vec3(sin(uTime*5.+q.x*4.+q.z*3.),sin(uTime*4.3+q.z*5.),cos(uTime*4.7+q.y*4.))*fl;
      if(h<1.6){ vec2 a=ip.xz-uMe.xz; float l=length(a); w.xz+=a/max(l,.1)*smoothstep(1.2,.2,l)*h*.6; } }
    transformed=q+transpose(im)*w/s2; }`, SWAYH = `${GROWN} varying vec4 vC,vD,vOwn; varying vec2 vU; varying vec3 vN,vO; uniform float uTime,uGust; uniform vec2 uWind; uniform vec3 uMe;`;
/** Bark, by its kind: furrowed, plated, smooth with dark flecks if it is pale, ringed, or ribbed like a cactus. */
const BARK = /* glsl */`void bark(vec2 u,float kind,inout vec3 alb,inout vec3 n,inout float ao,inout float gloss){ vec3 up=vec3(0.,1.,0.),r=normalize(cross(up,n)+1e-4); vec4 t=tx(5.,u*vec2(1.,.42)); vec2 tip=(t.xy-.5)*.9; float k=.3+t.a*1.4;
    if(kind>3.5){ float ok=smoothstep(2.4,.8,fwidth(u.x)*56.55),e=cos(u.x*56.55)*ok; tip=vec2(sin(u.x*56.55)*.8*ok,0.); k=.72+.4*e; k+=.9*smoothstep(.86,.97,e)*smoothstep(.35,.1,abs(fract(u.y*9.)-.5)); ao=.7+.3*e; gloss=.15; }
    else if(kind>2.5){ float f=fract(u.y*5.5+t.a*.35); tip=vec2((t.x-.5)*.4,(f<.2?-1.:.25)*.6); k=mix(.72,1.08,smoothstep(0.,.3,f))*(.6+t.a*.7); }
    else if(kind>1.5){ vec4 s=tx(4.,u*.5); float f=smoothstep(.64,.74,vn(u*vec2(7.,46.)))*smoothstep(.35,.6,vn(u*vec2(3.,5.)+9.)); float pale=smoothstep(.16,.42,dot(alb,vec3(.3,.6,.1))); /* dark bark has no dark flecks, but furrows */ k=mix(k,mix(.78+s.a*.35,.3,f)*(1.-.45*smoothstep(1.2,0.,u.y)*t.a),pale); tip=mix(tip,(s.xy-.5)*.5,pale); }
    else if(kind>.5){ vec4 s=tx(2.,u*vec2(1.,.62)); tip=(s.xy-.5)*1.1; k=.34+s.a*1.35; k*=.75+.35*t.a; ao=.55+.5*s.b; }
    alb*=k; n=normalize(n+(r*tip.x+up*tip.y)*.9); }`;
/** A texel of a leaf sheet in the colours of its plant: leaf, or flower; cooler in shade and warmer in light. */
const PAINTED = /* glsl */`vec3 painted(vec4 t,vec3 leaf,vec3 flower){ return mix(flower*.72,leaf*mix(vec3(.84,.96,1.14),vec3(1.08,1.02,.88),smoothstep(.25,.85,t.g)),t.r); }`;
M.leaf = matter('leaf', {
  side: 2, cover: true, head: SWAYH, vert: SWAYV, fhead: `varying vec4 vC,vD,vOwn; varying vec2 vU; varying vec3 vN,vO; uniform highp sampler2DArray uLeaf; ${TEX} ${BARK} ${PAINTED}`,
  surf: /* glsl */`{ n=normalize(vN); if(!gl_FrontFacing&&vU.x<0.&&vU.x>-.9) n=-n;
    if(vU.x<-.9){ vec3 b=vec3(0.),b2=b; vec4 t,t2; vec3 Q=vO+vOwn.x*17.; stone(2.,Q,n,.42,b,t); stone(2.,Q,n,1.7,b2,t2); float D=distance(vW,cameraPosition),near=smoothstep(26.,5.,D); alb=vC.rgb*(.3+t.a*1.4)*mix(1.,.55+t2.a*.9,near); n=normalize(n+b*1.4+b2*near); ao=(.55+.5*t.b)*mix(.5,1.,smoothstep(-.5,.1,vO.y)); gloss=uWet*.45;
      float up=smoothstep(.45,.85,n.y+(t.b-.5)); alb=mix(alb,vec3(.13,.14,.05),up*.4*(1.-uFrost)); alb=mix(alb,vD.rgb*(.5+t2.a),vD.a*smoothstep(.56,.7,vn(vO.xz*5.+vO.y*3.)*.7+t2.b*.35)*.8); }
    else if(vU.x<0.){ alb=vC.rgb; if(vD.a>=.5){ float k=(vD.a-.5)*2.; alb*=.75+.35*sin(vU.x*180.)*sin(vU.x*180.); glow=alb*k*mix(.25,3.4,uNight); thin=.4; gloss=.3; } else { bark(vec2((-vU.x-.04)*20.,vU.y*32.),floor(vD.a*10.+.5),alb,n,ao,gloss); gloss+=uWet*.4; if(vD.a<.15) alb=mix(alb,vec3(.13,.15,.06)*(.6+vn(vO.xz*4.+vO.y)),smoothstep(.45,.9,n.x*.5+.5)*smoothstep(4.,0.,vO.y)*.55); } }
    else { vec4 t=texture(uLeaf,vec3(vU,vOwn.w),-.6); float a=(t.b-.42)/max(fwidth(t.b),.0001)+.5; if(a<.08) discard; alpha=clamp(a,0.,1.); alb=painted(t,vC.rgb,vD.rgb)*(t.g*1.62); if(!gl_FrontFacing) alb*=1.08; thin=.75; ao=clamp(.5+vC.a*.6,.45,1.1); glow=vD.rgb*vD.a*(1.1-t.r)*t.g*mix(.1,3.,uNight); alpha*=smoothstep(.3,1.1,distance(vW,cameraPosition)); if(alpha<.04) discard; gloss=.05+uWet*.2; }
    alb=frosted(alb,.5*smoothstep(.2,.8,n.y)); }`,
});
M.leafShadow = new THREE.ShaderMaterial({ side: 2, uniforms: U, vertexShader: `${SWAYH} void main(){ vec3 transformed; ${SWAYV} gl_Position=projectionMatrix*modelViewMatrix*instanceMatrix*vec4(transformed,1.); }`,
  fragmentShader: depthOnly('vU.x>=0.&&texture(uLeaf,vec3(vU,vOwn.w)).b<.4', 'uniform highp sampler2DArray uLeaf; varying vec2 vU; varying vec4 vOwn;') });

/** A plant as `plant` in shape.js packs it. */
function leafGeom(q) { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(q.pos, 3)); [['normal', q.nor, 4], ['uv', q.uv, 2], ['aC', q.leaf, 4], ['aD', q.other, 4], ['aP', q.limb, 4]].forEach(([n, a, c]) => g.setAttribute(n, new THREE.BufferAttribute(a, c, true))); g.setIndex(new THREE.BufferAttribute(q.idx, 1)); g.boundingBox = new THREE.Box3(new Vector3(...q.lo), new Vector3(...q.hi)); g.boundingSphere = ballOf(q.ball); g.userData.few = q.few; return g; }
/** What share of a plant's leaves is made, by the setting for trees. Fewer are larger, so each plant keeps its shape. */
const leafShare = () => Q.trees < 1 ? .3 : Q.trees < 1.25 ? .64 : 1;
/** Only half the leaves throw shadows, but for the closest shadow map; at the lowest setting, in that one too. */
const thinShadow = (im, few) => { im.onBeforeShadow = (r, o, c, eye, g) => { if (few && (Q.shadow < 1 || eye.right > span[0])) g.setDrawRange(0, few); }; im.onAfterShadow = (r, o, c, eye, g) => { g.setDrawRange(0, Infinity); }; };

/* ---- Far trees are photographs of the near ones, turned to face you. Every picture is a layer of one album, so that trees of every kind can be drawn at once:
   `at` is where one stands and how tall, `pic` its layer and the picture's half width, height and foot in metres, `own` as for the near ones but for its breadth. ---- */
const farQuad = (() => { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute([-1, 0, 0, 1, 0, 0, 1, 1, 0, -1, 0, 0, 1, 1, 0, -1, 1, 0], 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(Array(6).fill([0, 1, 0]).flat(), 3)); return g; })();
const FARV = /* glsl */`float sc=at.w; vec3 rt=normalize(vec3(viewMatrix[0][0],0.,viewMatrix[2][0])); vP=vec2(position.x,position.y); vLy=vec2(pic.x,pic.y/pic.z); float hi=(pic.w+position.y*pic.z)*sc; vec3 w=at.xyz+rt*position.x*pic.y*sc*own.w*(own.x>.5?1.:-1.)+vec3(0.,hi,0.); w.xz+=leaning(own.xyz)*hi;`;
const album = (() => {
  const W = 192, H = 384, MOST = 400, taken = new Map(), uPic = F(null); let rt, desk, free; // as many kinds as are ever in sight at once; a card must manage 256, and nearly all do more
  const portrait = new THREE.ShaderMaterial({ side: 2, uniforms: { uLeaf: U.uLeaf, sheet: F(0), wide: F(1) }, vertexShader: 'attribute vec4 aC,aD; uniform float wide; varying vec4 vC; varying vec3 vD; varying vec2 vU; varying float vF; void main(){ vF=position.z/wide+normal.y*.3; vU=uv; vD=aD.rgb*aD.rgb; vC=vec4(aC.rgb*aC.rgb,clamp(length(position.xz)*.16+position.y*.03+.25,0.,1.)); gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.); }', fragmentShader: PAINTED + 'varying vec4 vC; varying vec3 vD; varying vec2 vU; varying float vF; uniform highp sampler2DArray uLeaf; uniform float sheet; void main(){ vec3 c=vC.rgb*mix(.42,1.2,smoothstep(-.7,.75,vF)); if(vU.x>=0.){ vec4 t=texture(uLeaf,vec3(vU,sheet)); if(t.b<.35) discard; c=painted(t,c,vD)*t.g*1.6*(.5+vC.a*.6); } else c*=.8; gl_FragColor=vec4(sqrt(c),1.); }' });
  const copy = new THREE.ShaderMaterial({ depthTest: false, depthWrite: false, blending: 0, uniforms: { t: F(null), level: F(0) }, vertexShader: 'varying vec2 u; void main(){ u=uv; gl_Position=vec4(position.xy,0.,1.); }', fragmentShader: 'varying vec2 u; uniform sampler2D t; uniform float level; void main(){ gl_FragColor=textureLod(t,u,level); }' });
  const flat = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), copy), wall = new THREE.Scene(), eye = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1); flat.frustumCulled = false; wall.add(flat);
  return {
    uPic,
    /** Takes a plant's picture, and gives the numbers for `pic`. `sheet` is where its leaves are. `mean` is the colour of its leaves, for the edges to fade into. If the album is full it is lent another of its kind. */
    take(R, slot, geo, mean, sheet) { portrait.uniforms.sheet.value = sheet;
      if (!free) { const gl = R.getContext(), n = Math.min(MOST, gl.getParameter(gl.MAX_ARRAY_TEXTURE_LAYERS)); free = Array.from({ length: n }, (_, i) => n - 1 - i); }
      const b = geo.boundingBox, w = Math.max(-b.min.x, b.max.x, -b.min.z, b.max.z) * 1.02, y0 = Math.max(-.3, b.min.y), h = b.max.y - y0, layer = free.pop();
      if (layer === undefined) return [[...taken].find(([, q]) => q === slot)?.[0] ?? 0, w, h, y0]; taken.set(layer, slot);
      const old = R.getRenderTarget(), oc = R.getClearColor(new Color()), oa = R.getClearAlpha(), sh = R.shadowMap.autoUpdate; R.shadowMap.autoUpdate = false;
      if (!rt) { // three.js makes room for the smaller sizes of an album but cannot fill them; that is done below
        desk = new THREE.WebGLRenderTarget(W, H, { generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter }); rt = new THREE.WebGLArrayRenderTarget(W, H, free.length + 1); rt.depthBuffer = false; Object.assign(rt.texture, { format: THREE.RGBAFormat, generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter }); R.setRenderTarget(rt, 0); rt.texture.generateMipmaps = false; uPic.value = rt.texture; copy.uniforms.t.value = desk.texture; }
      portrait.uniforms.wide.value = w; const cam = new THREE.OrthographicCamera(-w, w, y0 + h, y0, -60, 60), s = new THREE.Scene(), m = new THREE.Mesh(geo, portrait); m.frustumCulled = false; s.add(m);
      R.setRenderTarget(desk); R.setClearColor(new Color(...mean.map(v => Math.sqrt(v * .8))), 0); R.clear(); R.render(s, cam);
      for (let l = 0; W >> l || H >> l; l++) { rt.viewport.set(0, 0, Math.max(1, W >> l), Math.max(1, H >> l)); copy.uniforms.level.value = l; R.setRenderTarget(rt, layer, l); R.render(wall, eye); }
      R.setRenderTarget(old); R.setClearColor(oc, oa); R.shadowMap.autoUpdate = sh; return Object.assign([layer, w, h, y0], { layer });
    },
    free({ layer }) { if (taken.delete(layer)) free.push(layer); },
  };
})();
M.far = matter('far', { side: 2, cover: true, u: { uPic: album.uPic }, head: `attribute vec4 at,pic,own; varying vec2 vP; varying vec3 vR,vOwn; varying vec2 vLy; ${TELL}`, vert: `{ ${FARV} vR=rt; vOwn=own.xyz; transformed=w; }`, fhead: 'uniform sampler2DArray uPic; varying vec2 vP; varying vec3 vR,vOwn; varying vec2 vLy; ' + TELL,
    surf: `{ vec4 t=texture(uPic,vec3(vP.x*.5+.5,vP.y,vLy.x)); vec2 px=vP*vec2(vLy.y,1.)*384.,fw=fwidth(px); float small=max(max(fw.x,fw.y),1.); /* seen small, a crown is all half covered: keep its gaps, in leaf-sized flecks that stay where they are */
      float a=t.a+(h21(floor(px/exp2(ceil(log2(small)-.5)))+vLy.x)-.5)*.5*smoothstep(1.,2.5,small)*smoothstep(.04,.3,vP.y); a=(a-.52)/mix(max(fwidth(t.a),.0001),.5,smoothstep(1.,2.5,small))+.5; if(a<.08) discard; alpha=clamp(a,0.,1.); alb=tinge(t.rgb*t.rgb,vOwn); vec3 f=normalize(vec3(cameraPosition.x-vW.x,0.,cameraPosition.z-vW.z)); n=normalize(vR*vP.x*1.1+vec3(0.,vP.y*1.5-.45,0.)+f*.75); thin=.5; ao=.45+.6*vP.y; alb=frosted(alb,.5*smoothstep(.2,.8,n.y)); }` });
M.farShadow = new THREE.ShaderMaterial({ side: 2, uniforms: { ...U, uPic: album.uPic }, vertexShader: `attribute vec4 at,pic,own; varying vec2 vP; varying vec2 vLy; ${TELL} void main(){ ${FARV} gl_Position=projectionMatrix*viewMatrix*vec4(w,1.); }`, fragmentShader: depthOnly('texture(uPic,vec3(vP.x*.5+.5,vP.y,vLy.x)).a<.45', 'uniform sampler2DArray uPic; varying vec2 vP; varying vec2 vLy;') });
