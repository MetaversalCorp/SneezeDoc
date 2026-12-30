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
// mapservice.wasm - shows a world that comes from a map service.
//
// The module only asks the browser to connect. The browser then talks to the
// service itself, and loads more of the world as the viewer gets closer.
//
// The service is described in the fabric, at Services.Map.
//
// Build, from this folder:
//    cargo build --target wasm32-unknown-unknown --release --target-dir target
// Output: target/wasm32-unknown-unknown/release/mapservice.wasm
// ---------------------------------------------------------------------------

#![allow(non_snake_case, non_camel_case_types)]

use sneeze::*;

const SERVICE_NAME: &str = "Map";

struct MAPSERVICE;

impl INSTANCE for MAPSERVICE
{
   fn Open (pHost: &HOST)
   {
      // True means the browser found the entry and will try to connect. It does
      // not mean that the service answered.
      if pHost.Fabric ().Node_Map_Service_Ex (SERVICE_NAME)
      {
         pHost.Console ().Log ("mapservice: connecting to Services.Map");
      }
      else
      {
         pHost.Console ().Error ("mapservice: the fabric has no Services.Map");
      }
   }
}

sneeze::instance! (MAPSERVICE);
