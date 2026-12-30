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
// map.wasm - shows the node tree written in the fabric file.
//
// The module holds no scene of its own. It asks the browser to build the node
// tree found at Data.Scene in the fabric that loaded it.
//
// Build, from this folder:
//    cargo build --target wasm32-unknown-unknown --release --target-dir target
// Output: target/wasm32-unknown-unknown/release/map.wasm
// ---------------------------------------------------------------------------

#![allow(non_snake_case, non_camel_case_types)]

use sneeze::*;

// Where the scene is, inside the fabric's "Data" block. Paths are dot-separated
// and case-sensitive.
const SCENE_PATH: &str = "Scene";

struct MAP;

impl INSTANCE for MAP
{
   fn Open (pHost: &HOST)
   {
      let pNode = pHost.Fabric ().Node_Map_Data (SCENE_PATH);

      if pNode.IsValid ()
      {
         pHost.Console ().Log ("map: scene built from Data.Scene");
      }
      else
      {
         pHost.Console ().Error ("map: no usable node tree at Data.Scene");
      }
   }
}

sneeze::instance! (MAP);
