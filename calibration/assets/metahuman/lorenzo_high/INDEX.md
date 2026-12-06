# MetaHuman "Lorenzo": raw export (Epic MetaHuman content, see README_ORIGIN.md)

Unreal Engine 5.8.4 + MetaHuman Creator + Core Data, preset **Lorenzo**, cloud auto-rig (joints + blendshapes),
**Optimized** pipeline, quality **HIGH**. Binary FBX 2020, Unreal units (cm, Z-up), all LODs as an FBX LOD group.
Same layout as `lorenzo_raw` (see its INDEX.md for channel-packing notes, which apply here too).

> Same character as lorenzo_raw (MEDIUM), built at quality HIGH. See the 'Differences from MEDIUM' section below.

## Differences from MEDIUM (`lorenzo_raw`)

Same preset, same cloud rig, same grooms/outfit/hair colour; only the Optimized build quality differs.

| | MEDIUM (`lorenzo_raw`) | HIGH (this folder) |
|---|---|---|
| Face LODs (verts) | 4061 / 903 / 243 (= MetaHuman LOD3, 5, 7) | **19283** / 4061 / 903 / 243 (= MetaHuman LOD1, 3, 5, 7) |
| Body LODs (verts) | 6745 / 3310 / 948 | **25328** / 6745 / 3310 / 948 |
| Outfit LODs | 13894 / 4505 / 1427 / 798 | same |
| Bones | face 875, body 342 | same |
| Face material slots | 8 | 12: adds `head_LOD1_shader` → MI_Face_Skin_Baked_LOD1, `eyelashes_shader` → MI_Face_Eyelashes (LOD0 lashes), `saliva_shader` and `cartilage_shader` → M_Hide (hidden: do not render) |
| Face skin maps for LOD0 | T_Head_LOD3_BC/N/SRMF 2048, Scatter 512 | T_Head_LOD1_BC 2048, **T_Head_LOD1_N / _SRMF 4096**, Scatter 512 (the LOD3 set is not used at HIGH; LOD1 maps drive face LOD0+1) |
| Animated wrinkle maps | none (T_Flat placeholders) | T_Face_Basecolor_Animated_CM1..3 (512, blood-flow colour) + T_Face_Normal_Animated_WM1..3 (1024, wrinkle normals), blended by RigLogic wrinkle-map masks per expression |
| Body maps | T_Body_BC 8192 → 4096 in package, T_Body_N / SRMF 2048 | T_Body_BC 4096, **T_Body_N / SRMF 4096** |
| Eye iris/sclera baked maps | 1024 | 2048 |
| Teeth baked N / SRM | 1024 | 2048 |
| Hair cards | identical files (grooms do not depend on build quality) | same |
| Package size | 120 files, 212 MB | 126 files, 300 MB |

Rule of thumb for the engine: HIGH = MEDIUM + one more detailed LOD0 (face and body) + 2x maps for eyes/teeth/body detail + wrinkle maps.

## Meshes (`meshes/`)

| File | LOD verts | Skeleton | Material slots |
|---|---|---|---|
| SKM_MH_LorenzoHQ_BodyMesh.fbx | 25328 / 6745 / 3310 / 948 | metahuman_base_skel, 342 bones | 0 body_shader_shader → MI_Body_Baked |
| SKM_MH_LorenzoHQ_FaceMesh.fbx | 19283 / 4061 / 903 / 243 | Face_Archetype_Skeleton, 875 bones | 0 teeth_shader_shader → MI_Teeth_Baked · 1 saliva_shader_shader → M_Hide · 2 eyeLeft_shader_shader → MI_EyeL_Baked · 3 eyeRight_shader_shader → MI_EyeR_Baked · 4 eyeshell_shader_shader → MI_Face_EyeShell · 5 eyelashes_shader_shader → MI_Face_Eyelashes · 6 eyeEdge_shader_shader → MI_Face_LacrimalFluid · 7 cartilage_shader_shader → M_Hide · 8 head_LOD1_shader_shader → MI_Face_Skin_Baked_LOD1 · 9 eyelashes_HiLOD_shader_shader → MI_Face_EyelashesHiLODs · 10 head_LOD3_shader_shader → MI_Face_Skin_Baked_LOD3 · 11 head_LOD57_shader_shader → MI_Face_Skin_Baked_LOD5to7 |
| MH_LorenzoHQ_Outfits.fbx | 13894 / 4505 / 1427 / 798 | metahuman_base_skel, 342 bones | 0 M_DG_bodyShapeA_Short → MI_WI_DefaultGarment_M_DG_bodyShapeA_Short · 1 M_DG_bodyShapeA_Shirt → MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt · 2 M_DG_bodyShapeA_Short → MI_WI_DefaultGarment_M_DG_bodyShapeA_Short · 3 M_DG_bodyShapeA_Shirt → MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt · 4 M_DG_bodyShapeA_Short → MI_WI_DefaultGarment_M_DG_bodyShapeA_Short · 5 M_DG_bodyShapeA_Shirt → MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt · 6 M_DG_bodyShapeA_Short → MI_WI_DefaultGarment_M_DG_bodyShapeA_Short · 7 M_DG_bodyShapeA_Shirt → MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt |

Face and body share bone names; drive the face skeleton from the body pose.

## Hair cards (`hair_cards/`)

`*_Card(s)Mesh_Group0_LOD0..4` = cards, `*_Helmet_LOD5..7` = far-LOD shells (in head space).

| Mesh | verts | tris |
|---|---|---|
| Goatee_S_SoulpatchStrip_Helmet_LOD7 | 223 | 246 |
| Eyebrows_M_Dense_CardMesh_Group0_LOD0 | 5449 | 3494 |
| Eyebrows_M_Dense_CardMesh_Group0_LOD1 | 4224 | 2344 |
| Eyebrows_M_Dense_CardMesh_Group0_LOD2 | 3457 | 1804 |
| Eyebrows_M_Dense_CardMesh_Group0_LOD3 | 2530 | 1326 |
| Eyebrows_M_Dense_CardMesh_Group0_LOD4 | 1944 | 1000 |
| Hair_M_Layered_CardsMesh_Group0_LOD0 | 39852 | 37758 |
| Hair_M_Layered_CardsMesh_Group0_LOD1 | 17525 | 15441 |
| Hair_M_Layered_CardsMesh_Group0_LOD2 | 12812 | 10918 |
| Hair_M_Layered_CardsMesh_Group0_LOD3 | 6484 | 5494 |
| Hair_M_Layered_CardsMesh_Group0_LOD4 | 4396 | 3698 |
| Hair_M_Layered_Helmet_LOD5 | 635 | 968 |
| Hair_M_Layered_Helmet_LOD6 | 342 | 468 |
| Hair_M_Layered_Helmet_LOD7 | 234 | 277 |
| Mustache_M_Gunslinger_CardsMesh_Group0_LOD0 | 10636 | 9124 |
| Mustache_M_Gunslinger_CardsMesh_Group0_LOD1 | 8288 | 6848 |
| Mustache_M_Gunslinger_CardsMesh_Group0_LOD2 | 6179 | 4918 |
| Mustache_M_Gunslinger_CardsMesh_Group0_LOD3 | 3950 | 2912 |
| Mustache_M_Gunslinger_CardsMesh_Group0_LOD4 | 2730 | 1914 |
| Mustache_M_Gunslinger_Helmet_LOD5 | 556 | 935 |
| Mustache_M_Gunslinger_Helmet_LOD6 | 291 | 437 |
| Goatee_S_SoulpatchStrip_Helmet_LOD6 | 325 | 434 |
| Goatee_S_SoulpatchStrip_CardsMesh_Group0_LOD0 | 8579 | 7014 |
| Goatee_S_SoulpatchStrip_CardsMesh_Group0_LOD1 | 6580 | 5012 |
| Goatee_S_SoulpatchStrip_CardsMesh_Group0_LOD2 | 3378 | 2160 |
| Goatee_S_SoulpatchStrip_CardsMesh_Group0_LOD3 | 2624 | 1626 |
| Goatee_S_SoulpatchStrip_CardsMesh_Group0_LOD4 | 1850 | 1166 |
| Goatee_S_SoulpatchStrip_Helmet_LOD5 | 603 | 933 |
| Mustache_M_Gunslinger_Helmet_LOD7 | 176 | 256 |

### Hair colour (effective values on the built actor; hair has no colour texture)

| Component | Groom | Card material | melanin / redness / white / desat / hairRough / rough | hairDye |
|---|---|---|---|---|
| Hair | Hair_M_Layered | MI_WI_Hair_M_Layered_Hair_Cards | 0.85 / 0.25 / 0.3 / 0.1 / 0.37 / 0.61167 | None |
| Eyebrows | Eyebrows_M_Dense | MI_WI_Eyebrows_M_Dense_Facial_Hair | 0.85 / 0.25 / 0.2 / 0.1 / 0.37 / 0.61167 | None |
| Mustache | Mustache_M_Gunslinger | MI_WI_Mustache_M_Gunslinger_Facial_Hair | 0.85 / 0.25 / 0.3 / 0.1 / 0.37 / 0.61167 | [1.0, 1.0, 1.0, 1.0] |
| Beard | Goatee_S_SoulpatchStrip | MI_WI_Goatee_S_SoulpatchStrip_Facial_Hair | 0.85 / 0.25 / 0.3 / 0.1 / 0.37 / 0.61167 | [1.0, 1.0, 1.0, 1.0] |

Eyelashes (face mesh slot, coverage texture): melanin 0.3, redness 0.28, roughness 0.25.

## Textures (`textures/`, PNG; >4096 downscaled to 4096)

| File | size | used by (material:parameter) |
|---|---|---|
| DG_bodyShapeA_Shirt_AO.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:AO |
| DG_bodyShapeA_Shirt_Mask.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:Masks |
| DG_bodyShapeA_Shirt_Normal.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:normalmap |
| DG_bodyShapeA_Shirt_StitchMask.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:CustomStitch |
| DG_bodyShapeA_Short_AO.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:AO |
| DG_bodyShapeA_Short_Mask.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:Masks |
| DG_bodyShapeA_Short_Normal.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:normalmap |
| DG_bodyShapeA_Short_StitchMask.png | 4096x4096 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:CustomStitch |
| Eyebrows_M_Dense_CardsAtlas_Attribute.png | 2048x2048 | Eyebrows_M_Dense cards:Attribute |
| Eyebrows_M_Dense_CardsAtlas_Tangent.png | 256x256 | Eyebrows_M_Dense cards:Tangent |
| Goatee_S_SoulpatchStrip_CardsAtlas_Attribute.png | 2048x2048 | Goatee_S_SoulpatchStrip cards:Attribute |
| Goatee_S_SoulpatchStrip_CardsAtlas_Tangent.png | 256x256 | Goatee_S_SoulpatchStrip cards:Tangent |
| Hair_M_Layered_CardsAtlas_Attribute.png | 2048x2048 | Hair_M_Layered cards:Attribute |
| Hair_M_Layered_CardsAtlas_Tangent.png | 512x512 | Hair_M_Layered cards:Tangent |
| Mustache_M_Gunslinger_CardsAtlas_Attribute.png | 2048x2048 | Mustache_M_Gunslinger cards:Attribute |
| Mustache_M_Gunslinger_CardsAtlas_Tangent.png | 256x256 | Mustache_M_Gunslinger cards:Tangent |
| T_BakedNormal_LOD3.png | 256x256 | MI_Face_Skin_Baked_LOD3:Normal LOD Baked |
| T_BakedNormal_LOD5.png | 256x256 | MI_Face_Skin_Baked_LOD5to7:Normal LOD Baked |
| T_Body_BC.png | 4096x4096 | MI_Body_Baked:Basecolor Baked |
| T_Body_N.png | 4096x4096 | MI_Body_Baked:Normal Baked |
| T_Body_SRMF.png | 4096x4096 | MI_Body_Baked:SRMF Baked |
| T_Body_Scatter.png | 512x512 | MI_Body_Baked:Scatter Baked |
| T_EyeIrisL_BC.png | 2048x2048 | MI_EyeL_Baked:Iris Basecolor Baked |
| T_EyeIrisL_N.png | 2048x2048 | MI_EyeL_Baked:Iris Normal Baked |
| T_EyeIrisR_BC.png | 2048x2048 | MI_EyeR_Baked:Iris Basecolor Baked |
| T_EyeIrisR_N.png | 2048x2048 | MI_EyeR_Baked:Iris Normal Baked |
| T_EyeScleraL_BC.png | 2048x2048 | MI_EyeL_Baked:Sclera Basecolor Baked |
| T_EyeScleraL_N.png | 2048x2048 | MI_EyeL_Baked:Sclera Normal Baked |
| T_EyeScleraR_BC.png | 2048x2048 | MI_EyeR_Baked:Sclera Basecolor Baked |
| T_EyeScleraR_N.png | 2048x2048 | MI_EyeR_Baked:Sclera Normal Baked |
| T_EyeSclera_D.png | 2048x2048 | MI_EyeL_Baked:Sclera Basecolor; MI_EyeR_Baked:Sclera Basecolor |
| T_EyeSclera_N.png | 2048x2048 | MI_EyeL_Baked:Sclera Normal; MI_EyeR_Baked:Sclera Normal |
| T_Eyelashes_S_Sparse_Coverage.png | 2048x2048 | MI_Face_Eyelashes:Texture; MI_Face_EyelashesHiLODs:Texture |
| T_Face_Basecolor_Animated_CM1.png | 512x512 | MI_Face_Skin_Baked_LOD1:Basecolor Animated Delta cm1; MI_Face_Skin_Baked_LOD3:Basecolor Animated Delta cm1; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated Delta cm1 |
| T_Face_Basecolor_Animated_CM2.png | 512x512 | MI_Face_Skin_Baked_LOD1:Basecolor Animated Delta cm2; MI_Face_Skin_Baked_LOD3:Basecolor Animated Delta cm2; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated Delta cm2 |
| T_Face_Basecolor_Animated_CM3.png | 512x512 | MI_Face_Skin_Baked_LOD1:Basecolor Animated Delta cm3; MI_Face_Skin_Baked_LOD3:Basecolor Animated Delta cm3; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated Delta cm3 |
| T_Face_Normal_Animated_WM1.png | 1024x1024 | MI_Face_Skin_Baked_LOD1:Normal Animated Delta wm1; MI_Face_Skin_Baked_LOD3:Normal Animated Delta wm1; MI_Face_Skin_Baked_LOD5to7:Normal Animated Delta wm1 |
| T_Face_Normal_Animated_WM2.png | 1024x1024 | MI_Face_Skin_Baked_LOD1:Normal Animated Delta wm2; MI_Face_Skin_Baked_LOD3:Normal Animated Delta wm2; MI_Face_Skin_Baked_LOD5to7:Normal Animated Delta wm2 |
| T_Face_Normal_Animated_WM3.png | 1024x1024 | MI_Face_Skin_Baked_LOD1:Normal Animated Delta wm3; MI_Face_Skin_Baked_LOD3:Normal Animated Delta wm3; MI_Face_Skin_Baked_LOD5to7:Normal Animated Delta wm3 |
| T_Flat_Black_M.png | 32x32 | MI_Face_Skin_Baked_LOD1:Micro Skin Details Mask; MI_Face_Skin_Baked_LOD3:Micro Skin Details Mask; MI_Face_Skin_Baked_LOD5to7:Micro Skin Details Mask |
| T_Flat_Black_M_VT.png | 32x32 | MI_Body_Baked:SRMF Baked VT; MI_Face_Skin_Baked_LOD1:SRMF Baked VT; MI_Face_Skin_Baked_LOD3:SRMF Baked VT; MI_Face_Skin_Baked_LOD5to7:SRMF Baked VT |
| T_Flat_Grey_C_VT.png | 32x32 | MI_Body_Baked:Basecolor Baked VT; MI_Face_Skin_Baked_LOD1:Basecolor Baked VT; MI_Face_Skin_Baked_LOD3:Basecolor Baked VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Baked VT |
| T_Flat_Grey_HDR_C.png | 32x32 | MI_Body_Baked:Basecolor Animated Delta cm1; MI_Body_Baked:Basecolor Animated Delta cm2; MI_Body_Baked:Basecolor Animated Delta cm3 |
| T_Flat_Grey_linear.png | 32x32 | MI_Body_Baked:Normal Animated Delta wm1; MI_Body_Baked:Normal Animated Delta wm2; MI_Body_Baked:Normal Animated Delta wm3 |
| T_Flat_N.png | 16x16 | MI_Body_Baked:Normal Animated wm1; MI_Body_Baked:Normal Animated wm2; MI_Body_Baked:Normal Animated wm3; MI_Body_Baked:Normal LOD Baked; MI_Body_Baked:Normal Original; MI_Face_Skin_Baked_LOD1:Normal Animated wm1; MI_Face_Skin_Baked_LOD1:Normal Animated wm2; MI_Face_Skin_Baked_LOD1:Normal Animated wm3; MI_Face_Skin_Baked_LOD1:Normal LOD Baked; MI_Face_Skin_Baked_LOD1:Normal Original; MI_Face_Skin_Baked_LOD3:Normal Animated wm1; MI_Face_Skin_Baked_LOD3:Normal Animated wm2; MI_Face_Skin_Baked_LOD3:Normal Animated wm3; MI_Face_Skin_Baked_LOD3:Normal Original; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm1; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm2; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm3; MI_Face_Skin_Baked_LOD5to7:Normal Original |
| T_Flat_N_VT.png | 16x16 | MI_Body_Baked:Normal Animated wm1 VT; MI_Body_Baked:Normal Animated wm2 VT; MI_Body_Baked:Normal Animated wm3 VT; MI_Body_Baked:Normal Baked VT; MI_Body_Baked:Normal Original VT; MI_Face_Skin_Baked_LOD1:Normal Animated wm1 VT; MI_Face_Skin_Baked_LOD1:Normal Animated wm2 VT; MI_Face_Skin_Baked_LOD1:Normal Animated wm3 VT; MI_Face_Skin_Baked_LOD1:Normal Baked VT; MI_Face_Skin_Baked_LOD1:Normal Original VT; MI_Face_Skin_Baked_LOD3:Normal Animated wm1 VT; MI_Face_Skin_Baked_LOD3:Normal Animated wm2 VT; MI_Face_Skin_Baked_LOD3:Normal Animated wm3 VT; MI_Face_Skin_Baked_LOD3:Normal Baked VT; MI_Face_Skin_Baked_LOD3:Normal Original VT; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm1 VT; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm2 VT; MI_Face_Skin_Baked_LOD5to7:Normal Animated wm3 VT; MI_Face_Skin_Baked_LOD5to7:Normal Baked VT; MI_Face_Skin_Baked_LOD5to7:Normal Original VT |
| T_Flat_White_C.png | 32x32 | MI_Body_Baked:Basecolor Animated cm1; MI_Body_Baked:Basecolor Animated cm2; MI_Body_Baked:Basecolor Animated cm3; MI_Body_Baked:Basecolor Original; MI_Face_Skin_Baked_LOD1:Basecolor Animated cm1; MI_Face_Skin_Baked_LOD1:Basecolor Animated cm2; MI_Face_Skin_Baked_LOD1:Basecolor Animated cm3; MI_Face_Skin_Baked_LOD1:Basecolor Original; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm1; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm2; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm3; MI_Face_Skin_Baked_LOD3:Basecolor Original; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm1; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm2; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm3; MI_Face_Skin_Baked_LOD5to7:Basecolor Original |
| T_Flat_White_C_VT.png | 32x32 | MI_Body_Baked:Basecolor Animated cm1 VT; MI_Body_Baked:Basecolor Animated cm2 VT; MI_Body_Baked:Basecolor Animated cm3 VT; MI_Body_Baked:Basecolor Original VT; MI_Body_Baked:Scatter Baked VT; MI_Face_Skin_Baked_LOD1:Basecolor Animated cm1 VT; MI_Face_Skin_Baked_LOD1:Basecolor Animated cm2 VT; MI_Face_Skin_Baked_LOD1:Basecolor Animated cm3 VT; MI_Face_Skin_Baked_LOD1:Basecolor Original VT; MI_Face_Skin_Baked_LOD1:Scatter Baked VT; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm1 VT; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm2 VT; MI_Face_Skin_Baked_LOD3:Basecolor Animated cm3 VT; MI_Face_Skin_Baked_LOD3:Basecolor Original VT; MI_Face_Skin_Baked_LOD3:Scatter Baked VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm1 VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm2 VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Animated cm3 VT; MI_Face_Skin_Baked_LOD5to7:Basecolor Original VT; MI_Face_Skin_Baked_LOD5to7:Scatter Baked VT |
| T_Head_LOD1_BC.png | 2048x2048 | MI_Face_Skin_Baked_LOD1:Basecolor Baked; MI_Face_Skin_Baked_LOD3:Basecolor Baked |
| T_Head_LOD1_N.png | 4096x4096 | MI_Face_Skin_Baked_LOD1:Normal Baked; MI_Face_Skin_Baked_LOD3:Normal Baked |
| T_Head_LOD1_SRMF.png | 4096x4096 | MI_Face_Skin_Baked_LOD1:SRMF Baked; MI_Face_Skin_Baked_LOD3:SRMF Baked |
| T_Head_LOD1_Scatter.png | 512x512 | MI_Face_Skin_Baked_LOD1:Scatter Baked; MI_Face_Skin_Baked_LOD3:Scatter Baked |
| T_Head_LOD5to7_BC.png | 1024x1024 | MI_Face_Skin_Baked_LOD5to7:Basecolor Baked |
| T_Head_LOD5to7_N.png | 1024x1024 | MI_Face_Skin_Baked_LOD5to7:Normal Baked |
| T_Head_LOD5to7_SRMF.png | 1024x1024 | MI_Face_Skin_Baked_LOD5to7:SRMF Baked |
| T_Head_LOD5to7_Scatter.png | 256x256 | MI_Face_Skin_Baked_LOD5to7:Scatter Baked |
| T_Iris001_01_D.png | 1024x1024 | MI_EyeL_Baked:Iris; MI_EyeR_Baked:Iris |
| T_Iris_I_M.png | 1024x1024 | MI_EyeL_Baked:Iris Pattern Masks; MI_EyeR_Baked:Iris Pattern Masks |
| T_MH_BentNormal_AO.png | 1024x1024 | MI_Body_Baked:Bent Normal; MI_Face_Skin_Baked_LOD1:Bent Normal; MI_Face_Skin_Baked_LOD3:Bent Normal; MI_Face_Skin_Baked_LOD5to7:Bent Normal |
| T_Pores_FlowMap.png | 1024x1024 | MI_Body_Baked:Flow Map; MI_Face_Skin_Baked_LOD1:Flow Map; MI_Face_Skin_Baked_LOD3:Flow Map; MI_Face_Skin_Baked_LOD5to7:Flow Map |
| T_Pores_Horizontal_Normal3C.png | 512x511 | MI_Body_Baked:Horizontal N3C; MI_Face_Skin_Baked_LOD1:Horizontal N3C; MI_Face_Skin_Baked_LOD3:Horizontal N3C; MI_Face_Skin_Baked_LOD5to7:Horizontal N3C |
| T_Pores_Neutral_Normal3C.png | 512x511 | MI_Body_Baked:Neutral N3C; MI_Face_Skin_Baked_LOD1:Neutral N3C; MI_Face_Skin_Baked_LOD3:Neutral N3C; MI_Face_Skin_Baked_LOD5to7:Neutral N3C |
| T_Pores_Nose_Normal3C.png | 512x512 | MI_Body_Baked:Nose N3C; MI_Face_Skin_Baked_LOD1:Nose N3C; MI_Face_Skin_Baked_LOD3:Nose N3C; MI_Face_Skin_Baked_LOD5to7:Nose N3C |
| T_Pores_Vertical_Normal3C.png | 512x512 | MI_Body_Baked:Vertical N3C; MI_Face_Skin_Baked_LOD1:Vertical N3C; MI_Face_Skin_Baked_LOD3:Vertical N3C; MI_Face_Skin_Baked_LOD5to7:Vertical N3C |
| T_SkinMicro3_N.png | 1024x1024 | MI_Body_Baked:Micro Skin Details Normal; MI_Face_Skin_Baked_LOD1:Micro Skin Details Normal; MI_Face_Skin_Baked_LOD3:Micro Skin Details Normal; MI_Face_Skin_Baked_LOD5to7:Micro Skin Details Normal |
| T_Skin_Microtiling_M.png | 1024x1024 | MI_Body_Baked:Micro Skin Details Mask |
| T_Teeth_BC.png | 1024x1024 | MI_Teeth_Baked:Basecolor Baked |
| T_Teeth_BaseColor.png | 2048x2048 | MI_Teeth_Baked:BaseColor |
| T_Teeth_DetailNormal.png | 2048x2048 | MI_Teeth_Baked:Detail Normal |
| T_Teeth_N.png | 2048x2048 | MI_Teeth_Baked:Normal Baked |
| T_Teeth_Normal.png | 2048x2048 | MI_Teeth_Baked:Normal |
| T_Teeth_SRM.png | 2048x2048 | MI_Teeth_Baked:SRM Baked |
| T_Teeth_Scatter.png | 256x256 | MI_Teeth_Baked:Scatter Baked |
| T_iris_I_N.png | 1024x1024 | MI_EyeL_Baked:Iris Normal; MI_EyeR_Baked:Iris Normal |
| T_skinMicro3_CAV.png | 1024x1024 | MI_Body_Baked:Micro Skin Details Cavity; MI_Face_Skin_Baked_LOD1:Micro Skin Details Cavity; MI_Face_Skin_Baked_LOD3:Micro Skin Details Cavity; MI_Face_Skin_Baked_LOD5to7:Micro Skin Details Cavity |
| black_masks.png | 32x32 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:Print1Map; MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:Print2Map; MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:PrintGraphicMap; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:Print1Map; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:Print2Map; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:PrintGraphicMap |
| color_spectrum.png | 512x512 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:distort_matC_pearly; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:distort_matC_pearly |
| crease_a_tileable_N.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:Wrinkle_normal; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:Wrinkle_normal |
| macro_fibers_distort_h_A.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:MacroTex_Variation; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:MacroTex_Variation |
| macro_heather_04.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:B_MacroTex_Variation; MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:DetailTex_Color; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:B_MacroTex_Variation |
| macro_pilling_A.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:Pilling_A; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:Pilling_A |
| macro_pilling_N.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:Pill_n_map; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:Pill_n_map |
| micro_knit_front_H.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:DetailTex_Variation |
| micro_knit_front_N.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:detailTex_normal; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:detailTex_normal |
| micro_poplin_height.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:DetailTex_Variation |
| micro_weave_denim_diffuse.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:B_DetailTex_Variation; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:B_DetailTex_Variation |
| micro_weave_plain.png | 1024x1024 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:B_DetailTex_Color; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:B_DetailTex_Color |
| micro_weave_plain_normal.png | 2048x2048 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Shirt:B_detailTex_normal; MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:B_detailTex_normal |
| white.png | 64x64 | MI_WI_DefaultGarment_M_DG_bodyShapeA_Short:DetailTex_Color |

Missing (referenced but not exported): none

## Character parameters (MetaHuman Creator; baked into the textures)

- skin: `{'skin': "<Struct 'MetaHumanCharacterSkinProperties' (0x000001C288185000) {u: 0.399522, v: 0.450521, show_top_underwear: False, body_texture_index: 7, face_texture_index: 151, roughness: 1.060000, palm_lightness: 0.750000, palm_tint: 0.500000, palm_cavity_darkness: 0.150000, fingernail_tint_color: {r: 0.083333, g: 0.000000, b: 0.004665, a: 1.000000}, fingernail_tint_intensity: 0.000000, fingernail_metallic: 0.000000, fingernail_roughness: 0.500000, toenail_tint_color: {r: 0.083333, g: 0.000000, b: 0.004665, a: 1.000000}, toenail_tint_intensity: 0.000000, toenail_metallic: 0.000000, toenail_roughness: 0.500000}>", 'freckles': "<Struct 'MetaHumanCharacterFrecklesProperties' (0x000001C21914CB20) {density: 0.500000, strength: 0.200000, saturation: 0.600000, tone_shift: 0.650000, mask: None}>", 'accents': "<Struct 'MetaHumanCharacterAccentRegions' (0x000001C1D96B4440) {scalp: {redness: 0.5000`
- eyes: `{'eye_left': "<Struct 'MetaHumanCharacterEyeProperties' (0x000001BFD7655A00) {iris: {pattern: Iris001, rotation: 0.000000, primary_color_u: 0.830000, primary_color_v: 0.500000, secondary_color_u: 0.830000, secondary_color_v: 0.400000, color_blend: 0.600000, color_blend_softness: 0.300000, blend_method: Radial, shadow_details: 1.000000, limbal_ring_size: 0.780000, limbal_ring_softness: 0.100000, limbal_ring_color: {r: 0.581250, g: 0.581250, b: 0.581250, a: 1.000000}, global_saturation: 1.700000, global_tint: {r: 1.000000, g: 1.000000, b: 1.000000, a: 1.000000}}, pupil: {dilation: 0.950000, feather: 0.680000}, cornea: {size: 0.167000, limbus_softness: 0.054000, limbus_color: {r: 0.752942, g: 0.822786, b: 1.000000, a: 1.000000}}, sclera: {rotation: 0.250000, use_custom_tint: False, tint: {r: 0.908110, g: 0.884139, b: 0.872153, a: 1.000000}, transmission_spread: 0.120000, transmission_color:`

## Metadata
- `_report.json`: LODs, bone lists, materials
- `_materials.json`: all material params
- `_actor_material_params.json`: effective per-component values (hair colour)
