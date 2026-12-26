cbuffer C0 : register(b0) { float2 size; }; Texture2D tex : register(t0); SamplerState near : register(s0); struct V { float4 at : SV_Position; float2 uv : TEXCOORD; float4 color : COLOR; };
V vs(float2 at : POSITION, float2 uv : TEXCOORD, float4 color : COLOR) { V v; v.at = float4(at.x / size.x * 2 - 1, 1 - at.y / size.y * 2, 0, 1); v.uv = uv; v.color = color; return v; }
float4 fs(V v) : SV_Target { return v.color * tex.Sample(near, v.uv); }
