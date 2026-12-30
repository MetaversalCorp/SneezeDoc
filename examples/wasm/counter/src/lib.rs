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
// counter.wasm - a stool with a clickable panel above it.
//
// The module builds its own nodes, redraws the panel when a button is clicked,
// and keeps the count in the browser's storage so it is still there next time.
//
// Build, from this folder:
//    cargo build --target wasm32-unknown-unknown --release --target-dir target
// Output: target/wasm32-unknown-unknown/release/counter.wasm
// ---------------------------------------------------------------------------

#![allow(non_snake_case, non_camel_case_types)]

use std::cell::RefCell;
use std::collections::HashMap;

use sneeze::*;

const SCOPE:      eSNEEZE_ABI_SILO_SCOPE = eSNEEZE_ABI_SILO_SCOPE::kSNEEZE_ABI_SILO_SCOPE_PERMANENT_CONTAINER;
const COUNT_PATH: &str                   = "Counter.nCount";

struct STATE
{
   pPanel: NODE,
   nCount: i64,
}

// One module instance can serve several fabrics at once, so state is kept per
// fabric, keyed by HOST::Index.
thread_local!
{
   static STATES: RefCell<HashMap<u64, STATE>> = RefCell::new (HashMap::new ());
}

struct COUNTER;

impl INSTANCE for COUNTER
{
   fn Open (pHost: &HOST)
   {
      let pFabric = pHost.Fabric ();

      let mut pStoolObject = SNEEZE_ABI_MAPOBJECT::Physical ();
      pStoolObject.Name ("Stool").Reference ("assets/Stool.glb").Bound (0.32, 0.32, 0.43);

      let pStool = pFabric.Node_Root (&pStoolObject);

      // The panel stands on its position: this point is the middle of its bottom
      // edge, a little above the seat.
      let mut pPanelObject = SNEEZE_ABI_MAPOBJECT::Panel ();
      pPanelObject.Parent (pStool.Class (), pStool.ObjectIx ())
                  .Name ("Counter")
                  .Position (0.0, 0.0, 0.55)
                  .Bound (0.0, 0.64, 0.36);

      let pPanel = pFabric.Node_Open (&pPanelObject);

      if pPanel.IsValid ()
      {
         let nCount = pHost.Storage ().Get (SCOPE, COUNT_PATH).and_then (|sJson| sJson.parse::<i64> ().ok ()).unwrap_or (0);

         pPanel.Panel_Set (&Document (nCount));

         STATES.with (|States| States.borrow_mut ().insert (pHost.Index (), STATE { pPanel, nCount }));
      }
      else
      {
         pHost.Console ().Error ("counter: the panel node was refused");
      }
   }

   fn Close (pHost: &HOST)
   {
      STATES.with (|States| States.borrow_mut ().remove (&pHost.Index ()));
   }

   // A click landed on a panel element that has an id, or inside one.
   fn Pointer (pHost: &HOST, sId: &str)
   {
      STATES.with (|States|
      {
         if let Some (pState) = States.borrow_mut ().get_mut (&pHost.Index ())
         {
            let nCount = match sId
            {
               "less"  => pState.nCount - 1,
               "more"  => pState.nCount + 1,
               "reset" => 0,
               _       => pState.nCount,
            };

            if nCount != pState.nCount
            {
               pState.nCount = nCount;
               pState.pPanel.Panel_Set (&Document (nCount));
               pHost.Storage ().Set (SCOPE, COUNT_PATH, &nCount.to_string ());
            }
         }
      });
   }
}

// A panel document is RML, not HTML: every element is inline until its CSS says
// otherwise, so each one states its display.
fn Document (nCount: i64) -> String
{
   const STYLE: &str = "
      body   { display: block; width: 100%; height: 100%; font-family: Inter; color: #E9EEF6; }
      #card  { display: block; box-sizing: border-box; width: 100%; height: 100%; padding: 32dp; background-color: #16191EE6; border-radius: 24dp; text-align: center; }
      #title { display: block; font-size: 32dp; color: #C4CCD8; }
      #count { display: block; font-size: 128dp; margin: 24dp 0; }
      .btn   { display: inline-block; width: 180dp; padding: 16dp 0; margin: 0 12dp; font-size: 36dp; background-color: #2F6FED; border-radius: 14dp; }
      .btn:hover { background-color: #4C86F5; }
   ";

   format! (
      "<rml><head><style>{}</style></head><body><div id=\"card\">\
       <div id=\"title\">Clicks</div>\
       <div id=\"count\">{}</div>\
       <div id=\"less\" class=\"btn\">-1</div>\
       <div id=\"reset\" class=\"btn\">Reset</div>\
       <div id=\"more\" class=\"btn\">+1</div>\
       </div></body></rml>",
      STYLE, nCount
   )
}

sneeze::instance! (COUNTER);
