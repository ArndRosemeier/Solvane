# MetaHuman "Lorenzo": raw export (Epic MetaHuman content, see README_ORIGIN.md)

Source: Unreal Engine 5.8.4 + MetaHuman Creator + MetaHuman Creator Core Data, preset **Lorenzo**
(adult male, 1.82 m), cloud auto-rig (joints + blendshapes), **Optimized** pipeline, quality **MEDIUM**.
Export script: `C:\Projekte\MetaHumanTest\Scripts\mh_build_export.py` (Arnd's PC).
FBX files are binary FBX 2020, Unreal units (cm, Z-up), with all LODs as an FBX LOD group.

## Meshes (`meshes/`)

| File | LODs (verts) | Skeleton | Material slots (index: FBX slot name → UE material) |
|---|---|---|---|
| `SKM_MH_Lorenzo_FaceMesh.fbx` | 4061 / 903 / 243 (= MetaHuman LOD3, 5, 7) | Face_Archetype_Skeleton, 875 bones (body chain + FACIAL_*) | 0 teeth_shader → MI_Teeth_Baked · 1 eyeLeft_shader → MI_EyeL_Baked · 2 eyeRight_shader → MI_EyeR_Baked · 3 eyeshell_shader → MI_Face_EyeShell (eye occlusion/AO shell, translucent) · 4 eyeEdge_shader → MI_Face_LacrimalFluid (wet rim, translucent) · 5 eyelashes_HiLOD_shader → MI_Face_EyelashesHiLODs (cards) · 6 head_LOD3_shader → MI_Face_Skin_Baked_LOD3 · 7 head_LOD57_shader → MI_Face_Skin_Baked_LOD5to7 |
| `SKM_MH_Lorenzo_BodyMesh.fbx` | 6745 / 3310 / 948 | metahuman_base_skel, 342 bones | 0 body_shader → MI_Body_Baked |
| `MH_Lorenzo_Outfits.fbx` | 13894 / 4505 / 1427 / 798 | metahuman_base_skel (body) | even slots M_DG_bodyShapeA_Short → shorts material, odd slots M_DG_bodyShapeA_Shirt → T-shirt material (one Short + one Shirt slot per LOD) |

Face and body are separate skinned meshes that share bone names (root…head); drive the face skeleton from the body pose (UE does it with a leader-pose/copy-pose).
LOD0 = MetaHuman LOD3 for the face: the Optimized MEDIUM build drops LOD0–2. Full-detail head
(34,657 verts, 858 blendshapes) and the RigLogic DNA files stay on Arnd's PC (`export\MH_Lorenzo`).

## Hair cards (`hair_cards/`)

Static meshes, in head/face space (they attach to the face mesh; UE binds them to the head with a groom binding).
Per groom: `*_CardsMesh_Group0_LOD0..4.fbx` = card geometry; `*_Helmet_LOD5..7.fbx` = low-poly shells for far LODs.

| Groom | LOD0 verts/tris | Cards material (UE) | Atlas textures |
|---|---|---|---|
| Hair_M_Layered | 39852 / 37758 | MI_WI_Hair_M_Layered_Hair_Cards (parent M_hair_v4) | Hair_M_Layered_CardsAtlas_Attribute (2048), _Tangent (512) |
| Mustache_M_Gunslinger | 10636 / 9124 | MI_WI_Mustache_M_Gunslinger_Facial_Hair (M_Facial_Hair) | Mustache_M_Gunslinger_CardsAtlas_Attribute (2048), _Tangent (256) |
| Goatee_S_SoulpatchStrip | 8579 / 7014 | MI_WI_Goatee_S_SoulpatchStrip_Facial_Hair (M_Facial_Hair) | Goatee_…_CardsAtlas_Attribute (2048), _Tangent (256) |
| Eyebrows_M_Dense (cards LOD0–4 only) | 5449 / 3494 | MI_WI_Eyebrows_M_Dense_Facial_Hair (M_Facial_Hair) | Eyebrows_M_Dense_CardsAtlas_Attribute (2048), _Tangent (256) |

Atlas layout is UE `HairTextureLayout LAYOUT2`. Attribute atlas channels are NOT verified; UE convention is roughly depth / coverage / root-to-tip U / seed. Check the channels visually before relying on them. Tangent atlas: strand tangent in card space.
The hair has **no colour texture**: colour is computed from melanin parameters (UE `HairShadingModel`, physically based melanin → absorption).

### Hair / facial hair colour (effective values on the built actor, `_actor_material_params.json`)

| Groom | hairMelanin | hairRedness | WhiteAmount (grey) | Desat | HairRoughness | Roughness (effective) | hairDye |
|---|---|---|---|---|---|---|---|
| Hair_M_Layered | 0.85 | 0.25 | 0.3 | 0.1 | 0.37 | 0.61 | none |
| Mustache_M_Gunslinger | 0.85 | 0.25 | 0.3 | 0.1 | 0.37 | 0.61 | none (dye colour white, a=1, amount 0) |
| Goatee_S_SoulpatchStrip | 0.85 | 0.25 | 0.3 | 0.1 | 0.37 | 0.61 | none |
| Eyebrows_M_Dense | 0.85 | 0.25 | 0.2 | 0.1 | 0.37 | 0.61 | none |
| Eyelashes (face slot 5, coverage texture `T_Eyelashes_S_Sparse_Coverage`) | 0.3 | 0.28 | – | – | 0.25 | – | – |

Other hair params: MelaninVariationFine 0.7, MelaninVariationRough 0.4, RoughnessVariation 0.35, Spec0 0.45, Spec1 0.75, Scraggle 0.15;
cards material: OpacityNear/Far 2.0, OpacityPowNear/Far 0.5, PixelDepthOffset 1.0. Facial hair: OpacityNear 0.8, OpacityFar 0.4, RootFade 0.7.
Melanin 0.85 + redness 0.25 + 30 % white ≈ dark brown with grey ("salt and pepper").

## Textures (`textures/`, PNG; 83 files)

Baked = per-character textures the Optimized build produced; the rest are shared MetaHuman detail maps.
Channel packing (assumed from the names, not verified): **SRMF** = Specular, Roughness, Mask (cavity/AO), Flush (skin redness) in R/G/B/A; **SRM** (teeth) = Specular, Roughness, Mask.
Colour maps (BC/Basecolor/D) are sRGB; N/SRMF/Scatter/masks are linear.

| Material (mesh slot) | Texture → parameter |
|---|---|
| MI_Face_Skin_Baked_LOD3 (face 6) | T_Head_LOD3_BC 2048 → Basecolor · T_Head_LOD3_N 2048 → Normal · T_Head_LOD3_SRMF 2048 → SRMF · T_Head_LOD3_Scatter 512 → Scatter (SSS) · T_BakedNormal_LOD3 256 → "Normal LOD Baked" |
| MI_Face_Skin_Baked_LOD5to7 (face 7) | T_Head_LOD5to7_BC/N/SRMF 1024, _Scatter 256, T_BakedNormal_LOD5 256 |
| MI_Body_Baked (body 0) | T_Body_BC **4096** (downscaled from the 8192 original) · T_Body_N 2048 · T_Body_SRMF 2048 · T_Body_Scatter 512 · T_Skin_Microtiling_M → micro detail mask (Micro Skin Tiling 70, MaskA strength 1) |
| shared skin detail (face + body) | T_SkinMicro3_N, T_skinMicro3_CAV, T_MH_BentNormal_AO, T_Pores_FlowMap, T_Pores_{Neutral,Vertical,Horizontal,Nose}_Normal3C (optional micro detail) |
| MI_EyeL_Baked / MI_EyeR_Baked (face 1/2) | baked: T_EyeIris{L,R}_BC, T_EyeIris{L,R}_N, T_EyeSclera{L,R}_BC, T_EyeSclera{L,R}_N (1024) · shared: T_EyeSclera_D/N 2048, T_Iris001_01_D, T_iris_I_N, T_Iris_I_M (pattern masks) |
| MI_Teeth_Baked (face 0) | baked: T_Teeth_BC, T_Teeth_N, T_Teeth_SRM 1024, T_Teeth_Scatter 256 · shared: T_Teeth_BaseColor, T_Teeth_Normal, T_Teeth_DetailNormal 2048 |
| MI_Face_EyelashesHiLODs (face 5) | T_Eyelashes_S_Sparse_Coverage 2048 (opacity) |
| MI_Face_EyeShell / MI_Face_LacrimalFluid (face 3/4) | no textures (translucent shading only; can be skipped or rendered as a dark, low-alpha shell) |
| Shirt material (outfit odd slots) | DG_bodyShapeA_Shirt_{AO,Normal,Mask,StitchMask} 4096 · tileable detail: macro_heather_04, micro_knit_front_H/N, macro_pilling_A/N, macro_fibers_distort_h_A, micro_weave_plain(+_normal), micro_weave_denim_diffuse, crease_a_tileable_N, color_spectrum, black_masks |
| Shorts material (outfit even slots) | DG_bodyShapeA_Short_{AO,Normal,Mask,StitchMask} 4096 · tileable: micro_poplin_height, micro_knit_front_N, white, + same macro/weave set |
| placeholders | T_Flat_* (1×-sized neutral maps for unused animated-wrinkle/VT inputs): safe to ignore |

Garment colour: `diffuse_color_1` = `diffuse_color_2` = (0.591, 0.591, 0.591) linear → plain light-grey shirt and shorts; prints off.

### Eye parameters (both eyes)
Iris pattern Iris001, primary colour hue 0.83 / value 0.5 (brown), secondary hue 0.83 / value 0.4, blend 0.6 radial,
global saturation 1.7, limbal ring size 0.78 colour 0.581 grey, pupil dilation 0.95, feather 0.68, cornea size 0.167, limbus softness 0.054,
sclera tint (0.908, 0.884, 0.872), sclera transmission colour (0.541, 0.488, 0.483), vascularity 0.6 / coverage 0.205,
Iris Shadow Details Color (0.231, 0.134, 0.007).

### Skin parameters (MetaHuman Creator, already baked into the BC maps)
Skin tone UV (0.3995, 0.4505), body texture index 7, face texture index 151, roughness scale 1.06, freckles density 0.5 / strength 0.2.

### Teeth
Teeth Basecolor Multiply (0.946, 0.9, 1.0), Gum line multiply (1.0, 0.805, 0.65), teeth roughness 0.17, gums roughness 0.25.

## Metadata files
- `_report.json`: per-mesh LOD vertex counts, full bone name lists, material paths, texture sizes/compression/users.
- `_materials.json`: every material instance: parent chain, all scalar/vector/texture params, overridden params, groom card descriptions.
- `_actor_material_params.json`: effective values on the spawned MetaHuman actor (per-groom hair colour etc.).
