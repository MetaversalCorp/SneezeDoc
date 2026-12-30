// Copyright 2026 Metaversal Corporation
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

// ---------------------------------------------------------------------------
// panel.wasm - shows one panel whose document is written in the fabric file.
//
// The document (RML and CSS, as one string) is at Data.sPanel. The panel is
// 1.6 m wide and 1 m tall, stands on the fabric's origin, and turns to face the
// viewer.
//
// Build, from this folder:
//    cargo build --target wasm32-unknown-unknown --release --target-dir target
// Output: target/wasm32-unknown-unknown/release/panel.wasm
// ---------------------------------------------------------------------------

#![allow(non_snake_case, non_camel_case_types)]

use nanoserde::DeJson;
use sneeze::*;

const PANEL_PATH: &str = "sPanel";

struct PANEL;

impl INSTANCE for PANEL
{
   fn Open (pHost: &HOST)
   {
      // Get returns JSON text, so a string arrives with its quotes and escapes.
      // Parse it before use.
      let sRml = pHost.Data ().Get (PANEL_PATH).and_then (|sJson| String::deserialize_json (&sJson).ok ());

      match sRml
      {
         Some (sRml) =>
         {
            let mut pObject = SNEEZE_ABI_MAPOBJECT::Panel ();
            pObject.Name ("Panel").Bound (0.0, 1.6, 1.0);

            let pPanel = pHost.Fabric ().Node_Root (&pObject);

            if pPanel.IsValid ()
            {
               pPanel.Panel_Set (&sRml);
            }
            else
            {
               pHost.Console ().Error ("panel: the panel node was refused");
            }
         }
         None =>
         {
            pHost.Console ().Error ("panel: no document string at Data.sPanel");
         }
      }
   }
}

sneeze::instance! (PANEL);
