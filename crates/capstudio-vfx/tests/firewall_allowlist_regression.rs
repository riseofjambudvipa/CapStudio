// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_vfx::dubbing_timeline_plan::validate_dubbing_timeline_firewall;
use capstudio_vfx::musetalk_lipsync::validate_musetalk_license;
use capstudio_vfx::prompt_mask_track::validate_prompt_mask_model_firewall;

#[test]
fn vfx_firewalls_enforce_strict_prefixes_and_block_nc_tokens() {
    assert!(validate_prompt_mask_model_firewall("sam2.1-hiera-tiny-int8", "Apache-2.0").is_ok());
    assert!(validate_prompt_mask_model_firewall("sam2.1-hiera-tiny-nc", "Apache-2.0").is_err());
    assert!(validate_prompt_mask_model_firewall("unlicensed-thirdparty-bilateral", "Apache-2.0").is_err());

    assert!(validate_musetalk_license("musetalk-1.5-int8", "Apache-2.0").is_ok());
    assert!(validate_musetalk_license("musetalk-1.5-nc", "Apache-2.0").is_err());

    assert!(validate_dubbing_timeline_firewall("musetalk-1.5-int8", "Apache-2.0").is_ok());
    assert!(validate_dubbing_timeline_firewall("thirdparty-unlicensed-musetalk-fork", "Apache-2.0").is_err());
}
