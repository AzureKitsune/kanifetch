use super::*; // Gives access to private functions from parent

#[test]
fn test_parse_gpu_info_mesa_amd_dgpu() {
    let parsed_gpu_info = parse_mesa_gpu_glxinfo_output(&String::from(
        // not the full output
        "name of display: :0
            display: :0  screen: 0
            direct rendering: Yes
            Extended renderer info (GLX_MESA_query_renderer):
                Vendor: AMD (0x1002)
                Device: AMD Radeon RX 9070 XT (radeonsi, gfx1201, ACO, DRM 3.64) (0x7550)
                Version: 26.3.2
                Accelerated: yes
                Video memory: 16384MB
                Unified memory: no
            Memory info (GL_ATI_meminfo):",
    ));

    assert!(parsed_gpu_info.len() == 1);

    let first_gpu = parsed_gpu_info.first().unwrap();
    assert_eq!(first_gpu.name, "AMD Radeon RX 9070 XT");
    assert_eq!(first_gpu.is_discrete, true);
    assert_eq!(first_gpu.vendor, GPUVendor::AMD);
}
