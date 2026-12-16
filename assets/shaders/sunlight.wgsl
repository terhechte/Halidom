#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var<uniform> sun: vec4<f32>;

fn luminance(rgb:vec3<f32>) -> f32 {
    return dot(rgb,vec3<f32>(0.26,0.65,0.09));
}
fn pixel(uv:vec2<f32>) -> vec3<f32>{
    return textureSampleLevel(frame,linear_sampler,clamp(uv,vec2<f32>(0.),vec2<f32>(1.)),0.).rgb;
}
@fragment
fn fragment(in:FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv=in.uv;
    let noise=fract(52.982 * fract(dot(in.position.xy,vec2<f32>(0.06711056,0.00583715))));
    var col=pixel(uv);
    let l=luminance(col);
    // Warm shoulder and cool skylight in the toe of the curve.
    col=mix(vec3<f32>(l),col,0.93);
    col=pow(max(vec3<f32>(0.),col),vec3<f32>(1.09,1.065,1.06));
    col+=vec3<f32>(0.003,0.006,0.011)*(1.-smoothstep(0.,0.22,l));
    if sun.z>0. {
        let delta=sun.xy-uv;
        let d=length(delta*vec2<f32>(sun.w,1.));
        // Jittered radial integration of visible bright sky. Foreground
        // occluders break the light into shafts as the camera moves.
        var sum=0.;
        for(var i=0;i<24;i++){
            let t=(f32(i)+noise)/24.;
            let s=pixel(uv+delta*t);
            sum+=smoothstep(0.46,0.92,luminance(s))*(1.-t*0.56);
        }
        let source=smoothstep(0.38,0.85,luminance(pixel(sun.xy)));
        let flare=source*(0.25*exp(-7.*d)+0.6*exp(-32.*d));
        col+=vec3<f32>(1.,0.58,0.26)*sun.z*(flare+sum*0.024*exp(-2.2*d));
    }
    let corner=uv-vec2<f32>(0.5);
    col*=1.-0.39*smoothstep(0.07,0.52,dot(corner,corner));
    col+=(noise-0.5)*0.011*sqrt(max(l,0.01));
    return vec4<f32>(col,1.);
}
