<h1 align="center">Topcon Magnet Office - Field-to-Office Survey Processing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ea580c?style=flat" alt="Release 2026"></p>

<p align="center"><i>Topcon Magnet Office - survey data processing, point cloud registration, CAD drafting, field-to-office workflow</i></p>

<p align="center"><img src="./assets/cover.png" alt="Topcon Magnet Office on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Button</h2>

<p align="center">
  <a href="https://clisystems33.github.io/topcon-magnet-office/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Topcon Magnet Office

Topcon Magnet Office is a Windows desktop suite from Topcon Positioning Systems for processing survey, CAD, and point cloud data. It connects field collection with office deliverables, covering GNSS and total station imports, adjustment, drafting, and point cloud registration in one environment.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5, 2.5 GHz | Intel Core i7, 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 2 GB VRAM | Dedicated GPU, 4 GB VRAM for point clouds |
| Storage | 20 GB free space | SSD with 50 GB free space |
| Data workflow | Magnet Field compatible export | Magnet Field sync plus cloud project storage |

## Recipes

### Recipe 1: Import and adjust a GNSS field job

Bring raw GNSS observations from a field controller into an adjusted coordinate set.

1. Open File > Import and select the Magnet Field job file (.mjf) or raw observation file.
2. Choose the coordinate system and geoid model in the Import dialog.
3. Run Adjustments > Network Adjustment and review residuals per baseline.
4. Accept the adjustment and save the adjusted coordinates to the project.

**Gotcha:** A mismatched geoid model between field and office silently shifts elevations, so verify the geoid name on both ends before adjusting.

### Recipe 2: Register scan stations into a single point cloud

Combine multiple scanner setups into one aligned cloud for extraction.

1. Create a new point cloud project and import the scan files (e.g. .cl3 or .pts).
2. Use Registration > Cloud-to-Cloud to align overlapping stations.
3. Check the reported RMS error for each registration pair.
4. Run Registration > Optimize to refine the global alignment.

**Gotcha:** Stations with little overlap produce unreliable cloud-to-cloud matches, so add target-based registration for those setups.

### Recipe 3: Draft a topographic surface from survey points

Generate a TIN surface and contours from imported survey shots.

1. Open the point file in the Surface module and select the breakline layer.
2. Run Surface > Create TIN and set the triangle constraints.
3. Add breaklines under Surface > Edit to enforce edges.
4. Generate contours from Surface > Contours and label intervals.

**Gotcha:** Stray or duplicate points create spikes in the TIN, so filter the point set before building the surface.

### Recipe 4: Export stakeout data back to the field
​
Send computed design points and lines to a Magnet Field controller.

1. In the project, open the design layer and select the stakeout entities.
2. Run File > Export and choose the Magnet Field format.
3. Set the point naming and coordinate order to match the controller settings.
4. Copy the export to the controller and confirm the job opens in Magnet Field.

**Gotcha:** Coordinate order (N/E versus E/N) mismatches are a frequent cause of mis-staked points, so cross-check against the controller job settings.

### Recipe 5: Merge CAD drawings with survey coordinates

Overlay an imported DWG on the surveyed control to check alignment.

1. Use File > Import and bring in the DWG as a reference layer.
2. Run Drawing > Transform and pick control points common to the drawing and survey.
3. Apply a Helmert or similarity transformation and review residuals.
4. Save the transformed drawing to the project layer.

**Gotcha:** Drawings with units in feet versus meters will scale incorrectly after transformation, so set the source units before transforming.

### Recipe 6: Produce a volume report from two surfaces

Compare existing and design surfaces to report cut and fill.
​
1. Load the existing ground TIN and the design TIN into the Volumes module.
2. Set the comparison extents and the boundary polyline.
3. Run Volumes > Compute and review the cut, fill, and net values.
4. Export the report to PDF or CSV for the project file.
​
**Gotcha:** Surface boundaries that do not match create false volumes at the edges, so clip both surfaces with the same boundary.

## FAQ

### Can Magnet Office open raw total station files directly?

Yes. Raw observation files from Topcon total stations import through File > Import, where you select the instrument format and apply the adjustment workflow before saving coordinates.

### Does Magnet Office support cloud projects shared with Magnet Field?

Magnet Office connects to Topcon cloud project storage so jobs created in Magnet Field can be opened in the office and pushed back, provided both ends use the same project and coordinate settings.
​
### What point cloud formats can I import for registration?

Common scan formats such as .cl3, .pts, and .e57 import through the point cloud module, after which stations can be registered by cloud-to-cloud or target-based methods.

### How do I move a project between two office machines?

Use File > Export to package the project, or open it from the shared cloud project. Keep the coordinate system and geoid files available on the target machine to avoid reprojection prompts.

## Notes

Topcon and Magnet are trademarks of Topcon Positioning Systems, Inc. Topcon Magnet Office is a commercial product; licensing and module availability depend on the purchased edition. Feature names and menu paths may differ between releases.

<!-- m:dfa877ca85 -->
