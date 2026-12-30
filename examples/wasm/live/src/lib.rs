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
// live.wasm - the front end of a real-time service.
//
// The server owns the state: where each cube is, and how many viewers are
// connected. This module shows it and sends requests. Everyone looking at the
// fabric sees the same cubes, because nobody moves one locally.
//
// The server's address is in the fabric, at Services.Live.sConnect.
//
// Build, from this folder:
//    cargo build --target wasm32-unknown-unknown --release --target-dir target
// Output: target/wasm32-unknown-unknown/release/live.wasm
// ---------------------------------------------------------------------------

#![allow(non_snake_case, non_camel_case_types)]

use std::cell::RefCell;
use std::collections::HashMap;

use nanoserde::DeJson;
use sneeze::*;

const SERVICE_NAME:    &str = "Live";
const RECONNECT_MS:    i32  = 3000;
const TIMER_RECONNECT: u64  = 1;
const CUBE_SIZE:       f64  = 0.25;

#[derive(DeJson)]
struct SERVICE
{
   sConnect: String,
}

#[derive(DeJson)]
struct CUBE
{
   nId:         u32,
   dp3Position: [f64; 3],
}

// The one message the server sends.
#[derive(DeJson)]
struct UPDATE
{
   nViewer: u32,
   aCube:   Vec<CUBE>,
}

struct STATE
{
   sConnect: String,
   pRoot:    NODE,
   pPanel:   NODE,
   pSocket:  Option<SOCKET>,
   umpCube:  HashMap<u32, NODE>,
   sStatus:  String,
}

thread_local!
{
   static STATES: RefCell<HashMap<u64, STATE>> = RefCell::new (HashMap::new ());
}

struct LIVE;

impl INSTANCE for LIVE
{
   fn Open (pHost: &HOST)
   {
      let pService = pHost.Services ().Get (SERVICE_NAME).and_then (|sJson| SERVICE::deserialize_json (&sJson).ok ());

      match pService
      {
         Some (pService) =>
         {
            let pFabric = pHost.Fabric ();

            // An invisible root: a physical object with no model of its own.
            let mut pRootObject = SNEEZE_ABI_MAPOBJECT::Physical ();
            pRootObject.Name ("Live").Bound (4.0, 4.0, 3.0);

            let pRoot = pFabric.Node_Root (&pRootObject);

            let mut pPanelObject = SNEEZE_ABI_MAPOBJECT::Panel ();
            pPanelObject.Parent (pRoot.Class (), pRoot.ObjectIx ())
                        .Name ("Status")
                        .Position (0.0, 0.0, 1.5)
                        .Bound (0.0, 1.6, 0.5);

            let pPanel = pFabric.Node_Open (&pPanelObject);

            let pState = STATE { sConnect: pService.sConnect, pRoot, pPanel, pSocket: None, umpCube: HashMap::new (), sStatus: String::new () };

            STATES.with (|States| States.borrow_mut ().insert (pHost.Index (), pState));

            With_State (pHost, |pState| Connect (pHost, pState));
         }
         None =>
         {
            pHost.Console ().Error ("live: the fabric has no Services.Live.sConnect");
         }
      }
   }

   fn Close (pHost: &HOST)
   {
      STATES.with (|States| States.borrow_mut ().remove (&pHost.Index ()));
   }

   fn Socket_Opened (pHost: &HOST, _pSocket: SOCKET)
   {
      With_State (pHost, |pState| Status (pState, "Connected"));
   }

   // Every message must be taken with Recv or Recv_Text, or it stays queued.
   fn Socket_Received (pHost: &HOST, pSocket: SOCKET, _bBinary: bool, _nSize: i64)
   {
      let sText = pSocket.Recv_Text ();

      match UPDATE::deserialize_json (&sText)
      {
         Ok (Update) => With_State (pHost, |pState| Apply (pHost, pState, &Update)),
         Err (_)     => pHost.Console ().Warn ("live: a message was not understood"),
      }
   }

   // Runs after a failure too, so this is the one place to clean up and retry.
   fn Socket_Closed (pHost: &HOST, pSocket: SOCKET, _nCode: i32, _bClean: bool)
   {
      pSocket.Free ();

      With_State (pHost, |pState|
      {
         pState.pSocket = None;
         Status (pState, "Offline, retrying");
      });

      pHost.Timer ().Set (RECONNECT_MS, eSNEEZE_ABI_TIMER_UNIT::kSNEEZE_ABI_TIMER_UNIT_MS, TIMER_RECONNECT);
   }

   fn Timer (pHost: &HOST, _twTimerIx: u64, qwParam: u64)
   {
      if qwParam == TIMER_RECONNECT
      {
         With_State (pHost, |pState| Connect (pHost, pState));
      }
   }

   fn Pointer (pHost: &HOST, sId: &str)
   {
      if sId == "scatter"
      {
         With_State (pHost, |pState|
         {
            if let Some (pSocket) = &pState.pSocket
            {
               pSocket.Send_Text ("{\"sAction\":\"scatter\"}");
            }
         });
      }
   }
}

fn With_State<F: FnOnce (&mut STATE)> (pHost: &HOST, fnUse: F)
{
   STATES.with (|States|
   {
      if let Some (pState) = States.borrow_mut ().get_mut (&pHost.Index ())
      {
         fnUse (pState);
      }
   });
}

fn Connect (pHost: &HOST, pState: &mut STATE)
{
   let pSocket = pHost.Network ().Socket_Open (&pState.sConnect);

   if pSocket.IsValid ()
   {
      pState.pSocket = Some (pSocket);
      Status (pState, "Connecting");
   }
   else
   {
      pHost.Console ().Error (&format! ("live: not a ws:// or wss:// address: {}", pState.sConnect));
      Status (pState, "Bad server address");
   }
}

fn Apply (pHost: &HOST, pState: &mut STATE, Update: &UPDATE)
{
   for Cube in &Update.aCube
   {
      let [dX, dY, dZ] = Cube.dp3Position;

      match pState.umpCube.get (&Cube.nId)
      {
         Some (pNode) => pNode.Position_Set (dX, dY, dZ),
         None =>
         {
            let mut pObject = SNEEZE_ABI_MAPOBJECT::Physical ();
            pObject.Parent (pState.pRoot.Class (), pState.pRoot.ObjectIx ())
                   .Name (&format! ("Cube {}", Cube.nId))
                   .Reference ("assets/ColorCube.glb")
                   .Position (dX, dY, dZ)
                   .Scale (CUBE_SIZE)
                   .Bound (1.0, 1.0, 1.0);

            let pNode = pHost.Fabric ().Node_Open (&pObject);

            if pNode.IsValid ()
            {
               pState.umpCube.insert (Cube.nId, pNode);
            }
         }
      }
   }

   Status (pState, &format! ("Viewers: {}", Update.nViewer));
}

// Redraws the panel only when its text changes. Setting a panel's document draws
// the whole page again, so never do it on every update.
fn Status (pState: &mut STATE, sStatus: &str)
{
   const STYLE: &str = "
      body     { display: block; width: 100%; height: 100%; font-family: Inter; color: #E9EEF6; }
      #card    { display: block; box-sizing: border-box; width: 100%; height: 100%; padding: 60dp; background-color: #16191EE6; border-radius: 40dp; text-align: center; }
      #status  { display: block; font-size: 90dp; }
      #scatter { display: inline-block; margin-top: 50dp; padding: 24dp 80dp; font-size: 72dp; background-color: #2F6FED; border-radius: 24dp; }
      #scatter:hover { background-color: #4C86F5; }
   ";

   if pState.sStatus != sStatus
   {
      pState.sStatus = sStatus.to_string ();
      pState.pPanel.Panel_Set (&format! (
         "<rml><head><style>{}</style></head><body><div id=\"card\"><div id=\"status\">{}</div><div id=\"scatter\">Scatter</div></div></body></rml>",
         STYLE, sStatus
      ));
   }
}

sneeze::instance! (LIVE);
