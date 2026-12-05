# MetaHuman "Celeste": raw export (Epic MetaHuman content, see README_ORIGIN.md)

Unreal Engine 5.8.4 + MetaHuman Creator + Core Data, preset **Celeste**, cloud auto-rig (joints + blendshapes),
**Optimized** pipeline, quality **MEDIUM**. Binary FBX 2020, Unreal units (cm, Z-up), all LODs as an FBX LOD group.
Same layout as `lorenzo_raw` (see its INDEX.md for channel-packing notes, which apply here too).

> Adult woman preset, 1.78 m, long straight hair with bangs (Hair_L_StraightBangs). Note: render-vertex counts differ slightly from Lorenzo (face LOD0 4065 vs 4061, body LOD2 950 vs 948) because FBX vertices are split per normal/UV seam; the underlying MetaHuman topology (DNA) is shared.

## Meshes (`meshes/`)

| File | LOD verts | Skeleton | Material slots |
|---|---|---|---|
| SKM_MH_Celeste_BodyMesh.fbx | 6745 / 3310 / 950 | metahuman_base_skel, 342 bones | 0 body_shader_shader → MI_Body_Baked |
| SKM_MH_Celeste_FaceMesh.fbx | 4065 / 903 / 243 | Face_Archetype_Skeleton, 875 bones | 0 teeth_shader_shader → MI_Teeth_Baked · 1 eyeLeft_shader_shader → MI_EyeL_Baked · 2 eyeRight_shader_shader → MI_EyeR_Baked · 3 eyeshell_shader_shader → MI_Face_EyeShell · 4 eyeEdge_shader_shader → MI_Face_LacrimalFluid · 5 eyelashes_HiLOD_shader_shader → MI_Face_EyelashesHiLODs · 6 head_LOD3_shader_shader → MI_Face_Skin_Baked_LOD3 · 7 head_LOD57_shader_shader → MI_Face_Skin_Baked_LOD5to7 |
| MH_Celeste_Outfits.fbx | 13760 / 4747 / 1442 / 762 | metahuman_base_skel, 342 bones | 0 M_DG_bodyShapeB_Shirt → MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt · 1 M_DG_bodyShapeB_Short → MI_WI_DefaultGarment_M_DG_bodyShapeB_Short · 2 M_DG_bodyShapeB_Short → MI_WI_DefaultGarment_M_DG_bodyShapeB_Short · 3 M_DG_bodyShapeB_Shirt → MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt · 4 M_DG_bodyShapeB_Shirt → MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt · 5 M_DG_bodyShapeB_Short → MI_WI_DefaultGarment_M_DG_bodyShapeB_Short · 6 M_DG_bodyShapeB_Shirt → MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt · 7 bodytype2_short → bodytype2_short |

Face and body share bone names; drive the face skeleton from the body pose.

## Hair cards (`hair_cards/`)

`*_Card(s)Mesh_Group0_LOD0..4` = cards, `*_Helmet_LOD5..7` = far-LOD shells (in head space).

| Mesh | verts | tris |
|---|---|---|
| Hair_L_StraightBangs_Helmet_LOD6 | 301 | 436 |
| Eyebrows_M_SlightArch_CardsMesh_Group0_LOD0 | 6429 | 4368 |
| Eyebrows_M_SlightArch_CardsMesh_Group0_LOD1 | 4198 | 2744 |
| Eyebrows_M_SlightArch_CardsMesh_Group0_LOD2 | 2656 | 1660 |
| Eyebrows_M_SlightArch_CardsMesh_Group0_LOD3 | 2162 | 1322 |
| Eyebrows_M_SlightArch_CardsMesh_Group0_LOD4 | 1664 | 944 |
| Hair_L_StraightBangs_CardsMesh_Group0_LOD0 | 18160 | 22544 |
| Hair_L_StraightBangs_CardsMesh_Group1_LOD0 | 17012 | 19325 |
| Hair_L_StraightBangs_CardsMesh_Group0_LOD1 | 9404 | 10982 |
| Hair_L_StraightBangs_CardsMesh_Group1_LOD1 | 10568 | 11141 |
| Hair_L_StraightBangs_CardsMesh_Group0_LOD2 | 5099 | 5530 |
| Hair_L_StraightBangs_CardsMesh_Group1_LOD2 | 6501 | 6088 |
| Hair_L_StraightBangs_CardsMesh_Group0_LOD3 | 3892 | 4217 |
| Hair_L_StraightBangs_CardsMesh_Group1_LOD3 | 2772 | 2514 |
| Hair_L_StraightBangs_CardsMesh_Group0_LOD4 | 1582 | 1408 |
| Hair_L_StraightBangs_CardsMesh_Group1_LOD4 | 1280 | 1146 |
| Hair_L_StraightBangs_Helmet_LOD5 | 604 | 928 |
| Hair_L_StraightBangs_Helmet_LOD7 | 191 | 244 |

### Hair colour (effective values on the built actor; hair has no colour texture)

| Component | Groom | Card material | melanin / redness / white / desat / hairRough / rough | hairDye |
|---|---|---|---|---|
| Hair | Hair_L_StraightBangs | MI_WI_Hair_L_StraightBangs_Hair_Cards | 0.8 / 0.1 / 0.08 / 0.1 / 0.37 / 0.61167 | [0.21007, 0.0998, 0.09764, 1.0] |

Eyelashes (face mesh slot, coverage texture): melanin 0.3, redness 0.28, roughness 0.25.

## Textures (`textures/`, PNG; >4096 downscaled to 4096)

| File | size | used by (material:parameter) |
|---|---|---|
| DG_bodyShapeB_Shirt_AO.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:AO |
| DG_bodyShapeB_Shirt_Mask.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:Masks |
| DG_bodyShapeB_Shirt_Normal.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:normalmap |
| DG_bodyShapeB_Shirt_StitchMask.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:CustomStitch |
| DG_bodyShapeB_Short_AO.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:AO |
| DG_bodyShapeB_Short_Mask.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:Masks |
| DG_bodyShapeB_Short_Normal.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:normalmap |
| DG_bodyShapeB_Short_StitchMask.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:CustomStitch |
| Eyebrows_M_SlightArch_CardsAtlas_Attribute.png | 2048x2048 | Eyebrows_M_SlightArch cards:Attribute |
| Eyebrows_M_SlightArch_CardsAtlas_Tangent.png | 256x256 | Eyebrows_M_SlightArch cards:Tangent |
| Hair_L_StraightBangs_CardsAtlas_Attribute.png | 2048x2048 | Hair_L_StraightBangs cards:Attribute |
| Hair_L_StraightBangs_CardsAtlas_Tangent.png | 512x512 | Hair_L_StraightBangs cards:Tangent |
| T_BakedNormal_LOD3.png | 256x256 | MI_Face_Skin_Baked_LOD3:Normal LOD Baked |
| T_BakedNormal_LOD5.png | 256x256 | MI_Face_Skin_Baked_LOD5to7:Normal LOD Baked |
| T_Body_BC.png | 4096x4096 | MI_Body_Baked:Basecolor Baked |
| T_Body_N.png | 2048x2048 | MI_Body_Baked:Normal Baked |
| T_Body_SRMF.png | 2048x2048 | MI_Body_Baked:SRMF Baked |
| T_Body_Scatter.png | 512x512 | MI_Body_Baked:Scatter Baked |
| T_EyeIrisL_BC.png | 1024x1024 | MI_EyeL_Baked:Iris Basecolor Baked |
| T_EyeIrisL_N.png | 1024x1024 | MI_EyeL_Baked:Iris Normal Baked |
| T_EyeIrisR_BC.png | 1024x1024 | MI_EyeR_Baked:Iris Basecolor Baked |
| T_EyeIrisR_N.png | 1024x1024 | MI_EyeR_Baked:Iris Normal Baked |
| T_EyeScleraL_BC.png | 1024x1024 | MI_EyeL_Baked:Sclera Basecolor Baked |
| T_EyeScleraL_N.png | 1024x1024 | MI_EyeL_Baked:Sclera Normal Baked |
| T_EyeScleraR_BC.png | 1024x1024 | MI_EyeR_Baked:Sclera Basecolor Baked |
| T_EyeScleraR_N.png | 1024x1024 | MI_EyeR_Baked:Sclera Normal Baked |
| T_EyeSclera_D.png | 2048x2048 | MI_EyeL_Baked:Sclera Basecolor; MI_EyeR_Baked:Sclera Basecolor |
| T_EyeSclera_N.png | 2048x2048 | MI_EyeL_Baked:Sclera Normal; MI_EyeR_Baked:Sclera Normal |
| T_Eyelashes_L_ThickCurl_Coverage.png | 2048x2048 | MI_Face_EyelashesHiLODs:Texture |
| T_Flat_Black_M.png | 32x32 | MI_Face_Skin_Baked_LOD3:Micro Skin Details Mask; MI_Face_Skin_Baked_LOD5to7:Micro Skin Details Mask |
| T_Flat_Black_M_VT.png | 32x32 | MI_Body_Baked:SRMF Baked VT; MI_Face_Skin_Baked_LOD3:SRMF Baked VT; MI_Face_Skin_Baked_LOD5to7:SRMF Baked VT |
| T_Flat_Grey_C_VT.png | 32x32 | MI_Body_Baked:Basecolor Baked VT; MI_Face_Skin_Baked_LOD3:Basecolor Baked VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Baked VT |
| T_Flat_Grey_HDR_C.png | 32x32 | MI_Body_Baked:Basecolor Animated Delta cm1; MI_Body_Baked:Basecolor Animated Delta cm2; MI_Body_Baked:Basecolor Animated Delta cm3; MI_Face_Skin_Baked_LOD3:Basecolor Animated Delta cm1; MI_Face_Skin_Baked_LOD3:Basecolor Animated Delta cm2; MI_Face_Skin_Baked_LOD3:Basecolor Animated Delta cm3; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated Delta cm1; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated Delta cm2; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated Delta cm3 |
| T_Flat_Grey_linear.png | 32x32 | MI_Body_Baked:Normal Animated Delta wm1; MI_Body_Baked:Normal Animated Delta wm2; MI_Body_Baked:Normal Animated Delta wm3; MI_Face_Skin_Baked_LOD3:Normal Animated Delta wm1; MI_Face_Skin_Baked_LOD3:Normal Animated Delta wm2; MI_Face_Skin_Baked_LOD3:Normal Animated Delta wm3; MI_Face_Skin_Baked_LOD5to7:Normal Animated Delta wm1; MI_Face_Skin_Baked_LOD5to7:Normal Animated Delta wm2; MI_Face_Skin_Baked_LOD5to7:Normal Animated Delta wm3 |
| T_Flat_N.png | 16x16 | MI_Body_Baked:Normal Animated wm1; MI_Body_Baked:Normal Animated wm2; MI_Body_Baked:Normal Animated wm3; MI_Body_Baked:Normal LOD Baked; MI_Body_Baked:Normal Original; MI_Face_Skin_Baked_LOD3:Normal Animated wm1; MI_Face_Skin_Baked_LOD3:Normal Animated wm2; MI_Face_Skin_Baked_LOD3:Normal Animated wm3; MI_Face_Skin_Baked_LOD3:Normal Original; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm1; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm2; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm3; MI_Face_Skin_Baked_LOD5to7:Normal Original |
| T_Flat_N_VT.png | 16x16 | MI_Body_Baked:Normal Animated wm1 VT; MI_Body_Baked:Normal Animated wm2 VT; MI_Body_Baked:Normal Animated wm3 VT; MI_Body_Baked:Normal Baked VT; MI_Body_Baked:Normal Original VT; MI_Face_Skin_Baked_LOD3:Normal Animated wm1 VT; MI_Face_Skin_Baked_LOD3:Normal Animated wm2 VT; MI_Face_Skin_Baked_LOD3:Normal Animated wm3 VT; MI_Face_Skin_Baked_LOD3:Normal Baked VT; MI_Face_Skin_Baked_LOD3:Normal Original VT; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm1 VT; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm2 VT; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm3 VT; MI_Face_Skin_Baked_LOD5to7:Normal Baked VT; MI_Face_Skin_Baked_LOD5to7:Normal Original VT |
| T_Flat_White_C.png | 32x32 | MI_Body_Baked:Basecolor Animated cm1; MI_Body_Baked:Basecolor Animated cm2; MI_Body_Baked:Basecolor Animated cm3; MI_Body_Baked:Basecolor Original; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm1; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm2; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm3; MI_Face_Skin_Baked_LOD3:Basecolor Original; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm1; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm2; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm3; MI_Face_Skin_Baked_LOD5to7:Basecolor Original |
| T_Flat_White_C_VT.png | 32x32 | MI_Body_Baked:Basecolor Animated cm1 VT; MI_Body_Baked:Basecolor Animated cm2 VT; MI_Body_Baked:Basecolor Animated cm3 VT; MI_Body_Baked:Basecolor Original VT; MI_Body_Baked:Scatter Baked VT; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm1 VT; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm2 VT; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm3 VT; MI_Face_Skin_Baked_LOD3:Basecolor Original VT; MI_Face_Skin_Baked_LOD3:Scatter Baked VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm1 VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm2 VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm3 VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Original VT; MI_Face_Skin_Baked_LOD5to7:Scatter Baked VT |
| T_Head_LOD3_BC.png | 2048x2048 | MI_Face_Skin_Baked_LOD3:Basecolor Baked |
| T_Head_LOD3_N.png | 2048x2048 | MI_Face_Skin_Baked_LOD3:Normal Baked |
| T_Head_LOD3_SRMF.png | 2048x2048 | MI_Face_Skin_Baked_LOD3:SRMF Baked |
| T_Head_LOD3_Scatter.png | 512x512 | MI_Face_Skin_Baked_LOD3:Scatter Baked |
| T_Head_LOD5to7_BC.png | 1024x1024 | MI_Face_Skin_Baked_LOD5to7:Basecolor Baked |
| T_Head_LOD5to7_N.png | 1024x1024 | MI_Face_Skin_Baked_LOD5to7:Normal Baked |
| T_Head_LOD5to7_SRMF.png | 1024x1024 | MI_Face_Skin_Baked_LOD5to7:SRMF Baked |
| T_Head_LOD5to7_Scatter.png | 256x256 | MI_Face_Skin_Baked_LOD5to7:Scatter Baked |
| T_Iris001_01_D.png | 1024x1024 | MI_EyeL_Baked:Iris; MI_EyeR_Baked:Iris |
| T_Iris_I_M.png | 1024x1024 | MI_EyeL_Baked:Iris Pattern Masks; MI_EyeR_Baked:Iris Pattern Masks |
| T_MH_BentNormal_AO.png | 1024x1024 | MI_Body_Baked:Bent Normal; MI_Face_Skin_Baked_LOD3:Bent Normal; MI_Face_Skin_Baked_LOD5to7:Bent Normal |
| T_Pores_FlowMap.png | 1024x1024 | MI_Body_Baked:Flow Map; MI_Face_Skin_Baked_LOD3:Flow Map; MI_Face_Skin_Baked_LOD5to7:Flow Map |
| T_Pores_Horizontal_Normal3C.png | 512x511 | MI_Body_Baked:Horizontal N3C; MI_Face_Skin_Baked_LOD3:Horizontal N3C; MI_Face_Skin_Baked_LOD5to7:Horizontal N3C |
| T_Pores_Neutral_Normal3C.png | 512x511 | MI_Body_Baked:Neutral N3C; MI_Face_Skin_Baked_LOD3:Neutral N3C; MI_Face_Skin_Baked_LOD5to7:Neutral N3C |
| T_Pores_Nose_Normal3C.png | 512x512 | MI_Body_Baked:Nose N3C; MI_Face_Skin_Baked_LOD3:Nose N3C; MI_Face_Skin_Baked_LOD5to7:Nose N3C |
| T_Pores_Vertical_Normal3C.png | 512x512 | MI_Body_Baked:Vertical N3C; MI_Face_Skin_Baked_LOD3:Vertical N3C; MI_Face_Skin_Baked_LOD5to7:Vertical N3C |
| T_SkinMicro3_N.png | 1024x1024 | MI_Body_Baked:Micro Skin Details Normal; MI_Face_Skin_Baked_LOD3:Micro Skin Details Normal; MI_Face_Skin_Baked_LOD5to7:Micro Skin Details Normal |
| T_Skin_Microtiling_M.png | 1024x1024 | MI_Body_Baked:Micro Skin Details Mask |
| T_Teeth_BC.png | 1024x1024 | MI_Teeth_Baked:Basecolor Baked |
| T_Teeth_BaseColor.png | 2048x2048 | MI_Teeth_Baked:BaseColor |
| T_Teeth_DetailNormal.png | 2048x2048 | MI_Teeth_Baked:Detail Normal |
| T_Teeth_N.png | 1024x1024 | MI_Teeth_Baked:Normal Baked |
| T_Teeth_Normal.png | 2048x2048 | MI_Teeth_Baked:Normal |
| T_Teeth_SRM.png | 1024x1024 | MI_Teeth_Baked:SRM Baked |
| T_Teeth_Scatter.png | 256x256 | MI_Teeth_Baked:Scatter Baked |
| T_iris_I_N.png | 1024x1024 | MI_EyeL_Baked:Iris Normal; MI_EyeR_Baked:Iris Normal |
| T_skinMicro3_CAV.png | 1024x1024 | MI_Body_Baked:Micro Skin Details Cavity; MI_Face_Skin_Baked_LOD3:Micro Skin Details Cavity; MI_Face_Skin_Baked_LOD5to7:Micro Skin Details Cavity |
| black_masks.png | 32x32 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:Print1Map; MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:Print2Map; MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:PrintGraphicMap; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:Print1Map; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:Print2Map; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:PrintGraphicMap |
| color_spectrum.png | 512x512 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:distort_matC_pearly; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:distort_matC_pearly |
| crease_a_tileable_N.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:Wrinkle_normal; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:Wrinkle_normal |
| macro_fibers_distort_h_A.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:MacroTex_Variation; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:MacroTex_Variation |
| macro_heather_04.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:B_MacroTex_Variation; MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:DetailTex_Color; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:B_MacroTex_Variation |
| macro_pilling_A.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:Pilling_A; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:Pilling_A |
| macro_pilling_N.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:Pill_n_map; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:Pill_n_map |
| micro_knit_front_H.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:DetailTex_Variation |
| micro_knit_front_N.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:detailTex_normal; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:detailTex_normal |
| micro_poplin_height.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:DetailTex_Variation |
| micro_weave_denim_diffuse.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:B_DetailTex_Variation; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:B_DetailTex_Variation |
| micro_weave_plain.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:B_DetailTex_Color; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:B_DetailTex_Color |
| micro_weave_plain_normal.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Shirt:B_detailTex_normal; MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:B_detailTex_normal |
| white.png | 64x64 | MI_WI_DefaultGarment_M_DG_bodyShapeB_Short:DetailTex_Color |

Missing (referenced but not exported): none

## Character parameters (MetaHuman Creator; baked into the textures)

- skin: `{'skin': "<Struct 'MetaHumanCharacterSkinProperties' (0x00000215D84C7980) {u: 0.300638, v: 0.664062, show_top_underwear: True, body_texture_index: 3, face_texture_index: 99, roughness: 1.060000, palm_lightness: 0.750000, palm_tint: 0.500000, palm_cavity_darkness: 0.150000, fingernail_tint_color: {r: 0.083333, g: 0.000000, b: 0.004665, a: 1.000000}, fingernail_tint_intensity: 0.000000, fingernail_metallic: 0.000000, fingernail_roughness: 0.500000, toenail_tint_color: {r: 0.083333, g: 0.000000, b: 0.004665, a: 1.000000}, toenail_tint_intensity: 0.000000, toenail_metallic: 0.000000, toenail_roughness: 0.500000}>", 'freckles': "<Struct 'MetaHumanCharacterFrecklesProperties' (0x0000020C5FF9D2C0) {density: 0.500000, strength: 0.200000, saturation: 0.600000, tone_shift: 0.650000, mask: None}>", 'accents': "<Struct 'MetaHumanCharacterAccentRegions' (0x00000215C1C7C2A0) {scalp: {redness: 0.500000`
- eyes: `{'eye_left': "<Struct 'MetaHumanCharacterEyeProperties' (0x0000021169E73480) {iris: {pattern: Iris007, rotation: 0.000000, primary_color_u: 0.927432, primary_color_v: 0.242188, secondary_color_u: 0.949761, secondary_color_v: 0.174479, color_blend: 0.390000, color_blend_softness: 0.300000, blend_method: Structural, shadow_details: 0.500000, limbal_ring_size: 0.762500, limbal_ring_softness: 0.124000, limbal_ring_color: {r: 0.127438, g: 0.084376, b: 0.000000, a: 1.000000}, global_saturation: 2.000000, global_tint: {r: 1.000000, g: 1.000000, b: 1.000000, a: 1.000000}}, pupil: {dilation: 0.950000, feather: 0.450000}, cornea: {size: 0.165000, limbus_softness: 0.066000, limbus_color: {r: 0.076185, g: 0.082283, b: 0.109462, a: 1.000000}}, sclera: {rotation: 0.000000, use_custom_tint: False, tint: {r: 0.930853, g: 0.912815, b: 0.903796, a: 1.000000}, transmission_spread: 0.120000, transmission_co`

## Metadata
- `_report.json`: LODs, bone lists, materials
- `_materials.json`: all material params
- `_actor_material_params.json`: effective per-component values (hair colour)
