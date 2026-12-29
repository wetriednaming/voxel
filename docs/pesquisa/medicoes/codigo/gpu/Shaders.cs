static class Sh
{
    public const string Comum = "#version 460 core\nstruct Chunk{vec4 org;uvec4 a;uvec4 b;}; layout(std430,binding=1) readonly buffer C{Chunk ch[];};\n";
    const string Decod = @"
layout(std430,binding=0) readonly buffer Q{uvec2 quads[];};
void quad(uint vid,out vec3 p,out vec2 uv,out uint tipo,out uint ao,out uint luz,out uint d){
  uvec2 q=quads[vid>>2]; uint c=vid&3u; d=q.x>>25&7u; uint e=d>>1; bool flip=(e!=2u)==((d&1u)==0u); uvec2 k=uvec2((c&1u)^(flip?1u:0u),c>>1);
  p=vec3(q.x&31u,q.x>>5&31u,q.x>>10&31u); vec2 t=vec2(k)*vec2((q.x>>15&31u)+1u,(q.x>>20&31u)+1u); if((d&1u)==0u)p[e]+=1.0;
  if(e==0u){p.z+=t.x;p.y+=t.y;}else if(e==1u){p.x+=t.x;p.z+=t.y;}else{p.x+=t.x;p.y+=t.y;} uv=t; tipo=q.y&1023u; ao=q.y>>(10u+2u*(k.x+2u*k.y))&3u; luz=q.y>>18&255u; }";
    const string Luz = "const float FACE[6]=float[6](0.8,0.8,1.0,0.5,0.65,0.65);\nfloat ilum(uint ao,uint l,uint d){float s=float(l>>4)/15.0,b=float(l&15u)/15.0;return (0.03+max(s*s,b*b))*(0.4+0.2*float(ao))*FACE[d];}\n";
    const string Saidas = "layout(location=0) out vec3 vUV; layout(location=1) out float vL; layout(location=2) out vec3 vM; layout(location=3) flat out float vCeu;\n";
    // origem do chunk: uniform (um draw por chunk) ou gl_BaseInstance (indireto)
    static string Org(bool uni) => uni ? "layout(location=1) uniform vec3 uo;\n#define ORG uo\n" : "#define ORG ch[gl_BaseInstance].org.xyz\n";
    public static string VertPull(bool uni) => Comum + Decod + Luz + Saidas + Org(uni) + "layout(location=0) uniform mat4 vp;\nvoid main(){vec3 p;vec2 uv;uint t,ao,l,d;quad(uint(gl_VertexID),p,uv,t,ao,l,d);vec3 m=p+ORG;gl_Position=vp*vec4(m,1);vUV=vec3(uv,float(t));vL=ilum(ao,l,d);vM=m;vCeu=float(l>>4)/15.0*(d==2u?1.0:0.6);}";
    public static string VertAttr(bool uni) => Comum + Luz + Saidas + Org(uni) + "layout(location=0) in vec3 aP;layout(location=1) in vec2 aUV;layout(location=2) in uvec4 aD;layout(location=0) uniform mat4 vp;\nvoid main(){vec3 m=aP+ORG;gl_Position=vp*vec4(m,1);vUV=vec3(aUV,float(aD.x));vL=ilum(aD.y,aD.z,aD.w);vM=m;vCeu=float(aD.z>>4)/15.0*(aD.w==2u?1.0:0.6);}";
    public static string VertSombra = Comum + Decod + "layout(location=0) uniform mat4 vp;\nvoid main(){vec3 p;vec2 uv;uint t,ao,l,d;quad(uint(gl_VertexID),p,uv,t,ao,l,d);gl_Position=vp*vec4(p+ch[gl_BaseInstance].org.xyz,1);}";
    public static string FragVazio = "#version 460 core\nvoid main(){}";
    public static string Frag(bool sombra) => "#version 460 core\nlayout(binding=0) uniform sampler2DArray tex;layout(binding=1) uniform sampler2DShadow mapa;layout(location=2) uniform mat4 vs;layout(location=3) uniform vec3 cam;\nlayout(location=0) in vec3 vUV;layout(location=1) in float vL;layout(location=2) in vec3 vM;layout(location=3) flat in float vCeu;layout(location=0) out vec4 cor;\nvoid main(){vec3 a=texture(tex,vUV).rgb;float l=vL;" +
        (sombra ? "vec4 q=vs*vec4(vM,1);vec3 s=vec3(q.xy*0.5+0.5,q.z-0.0006);float r=0.0;if(all(greaterThan(s.xy,vec2(0)))&&all(lessThan(s.xy,vec2(1)))){for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++)r+=texture(mapa,vec3(s.xy+vec2(x,y)/2048.0,s.z));r/=9.0;}else r=1.0;l*=mix(0.55,1.15,r);" : "") +
        "float n=clamp(length(vM-cam)/1500.0,0.0,1.0);cor=vec4(mix(a*l,vec3(0.55,0.70,0.90),n*n),1);}";
    public const string Selecao = Comum + @"
layout(local_size_x=64) in; struct Cmd{uint n,inst,first;int bv;uint bi;};
layout(std430,binding=2) writeonly buffer D{Cmd cmd[];}; layout(std430,binding=3) buffer N{uint qtd;uint quadsTot;uint chunksTot;uint x;}; layout(std430,binding=4) buffer V{uint visto[];}; layout(std430,binding=5) buffer E{uint des[];}; layout(std430,binding=6) buffer L{uint cnt,ninst,first,bi;uint lista[];};
layout(location=0) uniform vec4 pl[6]; layout(location=6) uniform uint total; layout(location=7) uniform uint fase; layout(location=8) uniform uint quadro; layout(location=9) uniform vec3 cam; layout(location=10) uniform uint porDir;
void emitir(uint i,uint a,uint n){ if(n==0u)return; uint k=atomicAdd(qtd,1u); atomicAdd(quadsTot,n); cmd[k]=Cmd(n*6u,1u,0u,int(a*4u),i); }
void desenhar(uint i){ atomicAdd(chunksTot,1u); uint f[7]=uint[7](ch[i].a.x,ch[i].a.y,ch[i].a.z,ch[i].a.w,ch[i].b.x,ch[i].b.y,ch[i].b.z);
  if(porDir==0u){emitir(i,f[0],f[6]-f[0]);return;} vec3 o=ch[i].org.xyz; bool v[6]=bool[6](cam.x>o.x,cam.x<o.x+32.0,cam.y>o.y,cam.y<o.y+32.0,cam.z>o.z,cam.z<o.z+32.0);
  uint ini=0u; bool ab=false; for(int d=0;d<6;d++){ if(v[d]){ if(!ab){ini=f[d];ab=true;} } else if(ab){emitir(i,ini,f[d]-ini);ab=false;} } if(ab)emitir(i,ini,f[6]-ini); }
void main(){ uint i=gl_GlobalInvocationID.x; if(i>=total)return; vec3 c=ch[i].org.xyz+16.0; for(int k=0;k<6;k++) if(dot(pl[k].xyz,c)+pl[k].w < -16.0*(abs(pl[k].x)+abs(pl[k].y)+abs(pl[k].z))) return;
  if(fase==0u){desenhar(i);return;} bool perto=all(lessThan(abs(cam-c),vec3(18.0)));
  if(fase==1u){ lista[atomicAdd(ninst,1u)]=i; if(perto||visto[i]==quadro-1u){des[i]=quadro;desenhar(i);} if(perto)visto[i]=quadro; }
  else if(visto[i]==quadro&&des[i]!=quadro) desenhar(i); }";
    public const string VertCaixa = Comum + "layout(std430,binding=6) readonly buffer L{uint cnt,ninst,first,bi;uint lista[];};layout(location=0) uniform mat4 vp;layout(location=0) flat out uint id;\nvoid main(){id=lista[gl_InstanceID];int b=1<<gl_VertexID;vec3 k=vec3((0x287a&b)!=0,(0x02af&b)!=0,(0x31e3&b)!=0);gl_Position=vp*vec4(ch[id].org.xyz-0.05+k*32.1,1);}";
    public const string FragCaixa = "#version 460 core\nlayout(early_fragment_tests) in;layout(std430,binding=4) buffer V{uint visto[];};layout(location=8) uniform uint quadro;layout(location=0) flat in uint id;\nvoid main(){if(visto[id]!=quadro)visto[id]=quadro;}";
}
