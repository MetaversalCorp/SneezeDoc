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
// shared.wasm - a space where visitors see each other.
//
// Sends this visitor's camera to the server, and shows a cube for every other
// visitor the server lists. A cube floats just above where its visitor is, and
// turns as they look around. A panel over the stool says how many are here.
//
// The server's address is in the fabric, at Services.Shared.sConnect.
//
// Build, from this folder:
//    cargo build --target wasm32-unknown-unknown --release --target-dir target
// Output: target/wasm32-unknown-unknown/release/shared.wasm
// ---------------------------------------------------------------------------

#![allow(non_snake_case, non_camel_case_types)]

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use nanoserde::{DeJson, SerJson};
use sneeze::*;

const SERVICE_NAME:    &str = "Shared";
const RECONNECT_MS:    i32  = 3000;
const TIMER_RECONNECT: u64  = 1;
const TIMER_TICK:      u64  = 2;
const TICK_HZ:         i32  = 30;
const TICKS_PER_SEND:  u32  = 3;       // so 10 times a second at most
const SMOOTHING:       f64  = 0.25;    // the part of the way a cube moves each tick
const CUBE_SIZE:       f64  = 0.3;
const CUBE_ABOVE:      f64  = 0.25;    // from the visitor's eye to the cube

#[derive(DeJson)]
struct SERVICE
{
   sConnect: String,
}

// Where a visitor is, and which way they look. Sent to the server as it is.
#[derive(Clone, PartialEq, DeJson, SerJson)]
struct POSE
{
   dp3Position: [f64; 3],
   dq4Rotation: [f64; 4],
}

#[derive(DeJson)]
struct VISITOR
{
   nId:  u32,
   Pose: POSE,
}

// The one message the server sends: every visitor except this one.
#[derive(DeJson)]
struct UPDATE
{
   aVisitor: Vec<VISITOR>,
}

struct CUBE
{
   pNode:  NODE,
   Shown:  POSE,
   Target: POSE,
}

struct STATE
{
   sConnect:   String,
   pRoot:      NODE,
   pPanel:     NODE,
   sStatus:    String,
   pSocket:    Option<SOCKET>,
   bConnected: bool,
   pSent:      Option<POSE>,
   nTick:      u32,
   umpCube:    HashMap<u32, CUBE>,
}

thread_local!
{
   static STATES: RefCell<HashMap<u64, STATE>> = RefCell::new (HashMap::new ());
}

struct SHARED;

impl INSTANCE for SHARED
{
   fn Open (pHost: &HOST)
   {
      let pService = pHost.Services ().Get (SERVICE_NAME).and_then (|sJson| SERVICE::deserialize_json (&sJson).ok ());

      match pService
      {
         Some (pService) =>
         {
            let (pRoot, pPanel) = Build_Room (pHost);
            let pState = STATE { sConnect: pService.sConnect, pRoot, pPanel, sStatus: String::new (), pSocket: None, bConnected: false, pSent: None, nTick: 0, umpCube: HashMap::new () };

            STATES.with (|States| States.borrow_mut ().insert (pHost.Index (), pState));

            With_State (pHost, |pState| Connect (pHost, pState));

            pHost.Timer ().Interval (TICK_HZ, eSNEEZE_ABI_TIMER_UNIT::kSNEEZE_ABI_TIMER_UNIT_HZ, TIMER_TICK);
         }
         None =>
         {
            pHost.Console ().Error ("shared: the fabric has no Services.Shared.sConnect");
         }
      }
   }

   fn Close (pHost: &HOST)
   {
      STATES.with (|States| States.borrow_mut ().remove (&pHost.Index ()));
   }

   fn Socket_Opened (pHost: &HOST, _pSocket: SOCKET)
   {
      pHost.Console ().Log ("shared: connected");

      With_State (pHost, |pState| pState.bConnected = true);
   }

   fn Socket_Received (pHost: &HOST, pSocket: SOCKET, _bBinary: bool, _nSize: i64)
   {
      let sText = pSocket.Recv_Text ();

      match UPDATE::deserialize_json (&sText)
      {
         Ok (Update) => With_State (pHost, |pState| Apply (pHost, pState, Update)),
         Err (_)     => pHost.Console ().Warn ("shared: a message was not understood"),
      }
   }

   // Runs after a failure too. The other visitors may have moved or left by the
   // time the server is back, so their cubes go now.
   fn Socket_Closed (pHost: &HOST, pSocket: SOCKET, _nCode: i32, _bClean: bool)
   {
      pSocket.Free ();

      With_State (pHost, |pState|
      {
         pState.pSocket    = None;
         pState.bConnected = false;
         pState.pSent      = None;

         Status (pState, "Offline, retrying");

         for (_, Cube) in pState.umpCube.drain ()
         {
            pHost.Fabric ().Node_Close (Cube.pNode);
         }
      });

      pHost.Timer ().Set (RECONNECT_MS, eSNEEZE_ABI_TIMER_UNIT::kSNEEZE_ABI_TIMER_UNIT_MS, TIMER_RECONNECT);
   }

   fn Timer (pHost: &HOST, _twTimerIx: u64, qwParam: u64)
   {
      With_State (pHost, |pState|
      {
         match qwParam
         {
            TIMER_RECONNECT => Connect (pHost, pState),
            TIMER_TICK      => Tick (pHost, pState),
            _               => {},
         }
      });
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

// Something to walk around: a stool with a bucket on it and a panel above, under
// an invisible root. Returns the root and the panel.
fn Build_Room (pHost: &HOST) -> (NODE, NODE)
{
   let pFabric = pHost.Fabric ();

   let mut pRootObject = SNEEZE_ABI_MAPOBJECT::Physical ();
   pRootObject.Name ("Room").Bound (20.0, 20.0, 4.0);

   let pRoot = pFabric.Node_Root (&pRootObject);

   let mut pStoolObject = SNEEZE_ABI_MAPOBJECT::Physical ();
   pStoolObject.Parent (pRoot.Class (), pRoot.ObjectIx ()).Name ("Stool").Reference ("assets/Stool.glb").Bound (0.3, 0.32, 0.43);

   let pStool = pFabric.Node_Open (&pStoolObject);

   let mut pBucketObject = SNEEZE_ABI_MAPOBJECT::Physical ();
   pBucketObject.Parent (pStool.Class (), pStool.ObjectIx ()).Name ("Bucket").Reference ("assets/Bucket.glb").Position (0.0, 0.0, 0.428).Bound (0.25, 0.24, 0.21);

   pFabric.Node_Open (&pBucketObject);

   let mut pPanelObject = SNEEZE_ABI_MAPOBJECT::Panel ();
   pPanelObject.Parent (pRoot.Class (), pRoot.ObjectIx ()).Name ("Status").Position (0.0, 0.0, 0.9).Bound (0.0, 1.6, 0.5);

   (pRoot, pFabric.Node_Open (&pPanelObject))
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
      Status (pState, "Bad server address");
      pHost.Console ().Error (&format! ("shared: not a ws:// or wss:// address: {}", pState.sConnect));
   }
}

fn Apply (pHost: &HOST, pState: &mut STATE, Update: UPDATE)
{
   let pFabric = pHost.Fabric ();
   let usId: HashSet<u32> = Update.aVisitor.iter ().map (|Visitor| Visitor.nId).collect ();

   match usId.len ()
   {
      0  => Status (pState, "Nobody else is here"),
      1  => Status (pState, "1 other visitor is here"),
      n  => Status (pState, &format! ("{} other visitors are here", n)),
   }

   // Those who left.
   pState.umpCube.retain (|nId, Cube|
   {
      let bHere = usId.contains (nId);

      if !bHere
      {
         pFabric.Node_Close (Cube.pNode);
      }

      bHere
   });

   // Those who are here. Tick does the moving.
   for Visitor in Update.aVisitor
   {
      match pState.umpCube.get_mut (&Visitor.nId)
      {
         Some (Cube) => Cube.Target = Visitor.Pose,
         None =>
         {
            let [dX, dY, dZ]     = Visitor.Pose.dp3Position;
            let [qX, qY, qZ, qW] = Visitor.Pose.dq4Rotation;

            let mut pObject = SNEEZE_ABI_MAPOBJECT::Physical ();
            pObject.Parent (pState.pRoot.Class (), pState.pRoot.ObjectIx ())
                   .Name (&format! ("Visitor {}", Visitor.nId))
                   .Reference ("assets/ColorCube.glb")
                   .Position (dX, dY, dZ + CUBE_ABOVE)
                   .Rotation (qX, qY, qZ, qW)
                   .Scale (CUBE_SIZE)
                   .Bound (1.0, 1.0, 1.0);

            let pNode = pFabric.Node_Open (&pObject);

            if pNode.IsValid ()
            {
               pState.umpCube.insert (Visitor.nId, CUBE { pNode, Shown: Visitor.Pose.clone (), Target: Visitor.Pose });
            }
         }
      }
   }
}

// Redraws the panel only when its text changes. Updates come 10 times a second.
fn Status (pState: &mut STATE, sStatus: &str)
{
   const STYLE: &str = "
      body    { display: block; width: 100%; height: 100%; font-family: Inter; color: #E9EEF6; }
      #card   { display: block; box-sizing: border-box; width: 100%; height: 100%; padding: 60dp; background-color: #16191EE6; border-radius: 40dp; text-align: center; }
      #status { display: block; font-size: 110dp; }
      .help   { display: block; margin-top: 24dp; font-size: 56dp; color: #C4CCD8; }
   ";

   if pState.sStatus != sStatus
   {
      pState.sStatus = sStatus.to_string ();
      pState.pPanel.Panel_Set (&format! (
         "<rml><head><style>{}</style></head><body><div id=\"card\"><div id=\"status\">{}</div><div class=\"help\">Each coloured cube is another visitor.</div><div class=\"help\">Open this in a second window, then walk around.</div></div></body></rml>",
         STYLE, sStatus
      ));
   }
}

fn Tick (pHost: &HOST, pState: &mut STATE)
{
   // Move each cube part of the way to where its visitor was last seen.
   for Cube in pState.umpCube.values_mut ()
   {
      if Cube.Shown != Cube.Target
      {
         Cube.Shown = Between (&Cube.Shown, &Cube.Target, SMOOTHING);

         let [dX, dY, dZ]     = Cube.Shown.dp3Position;
         let [qX, qY, qZ, qW] = Cube.Shown.dq4Rotation;

         Cube.pNode.Position_Set (dX, dY, dZ + CUBE_ABOVE);
         Cube.pNode.Rotation_Set (qX, qY, qZ, qW);
      }
   }

   pState.nTick += 1;

   if pState.bConnected  &&  pState.nTick % TICKS_PER_SEND == 0
   {
      Send_Pose (pHost, pState);
   }
}

// Sends this visitor's camera, if it moved since the last time.
fn Send_Pose (pHost: &HOST, pState: &mut STATE)
{
   let pViewport = pHost.Viewport ();

   if let (Some (pSocket), Some ((dX, dY, dZ)), Some ((qX, qY, qZ, qW))) = (&pState.pSocket, pViewport.Position (), pViewport.Rotation ())
   {
      let Pose = POSE { dp3Position: [dX, dY, dZ], dq4Rotation: [qX, qY, qZ, qW] };

      if pState.pSent.as_ref () != Some (&Pose)  &&  pSocket.Send_Text (&Pose.serialize_json ())
      {
         pState.pSent = Some (Pose);
      }
   }
}

// A pose part of the way from A to B. When what is left is too small to see, it
// is B, so that a cube at rest costs nothing.
fn Between (A: &POSE, B: &POSE, dPart: f64) -> POSE
{
   let mut Result = B.clone ();
   let     dDot: f64 = (0 .. 4).map (|i| A.dq4Rotation[i] * B.dq4Rotation[i]).sum ();
   let     dFar: f64 = (0 .. 3).map (|i| (A.dp3Position[i] - B.dp3Position[i]).abs ()).sum ();

   if dFar > 0.001  ||  dDot.abs () < 0.999999
   {
      // q and -q are the same turn. Take the shorter way round.
      let dSign = if dDot < 0.0 { -1.0 } else { 1.0 };

      for i in 0 .. 3
      {
         Result.dp3Position[i] = A.dp3Position[i] + (B.dp3Position[i] - A.dp3Position[i]) * dPart;
      }

      for i in 0 .. 4
      {
         Result.dq4Rotation[i] = A.dq4Rotation[i] + (B.dq4Rotation[i] * dSign - A.dq4Rotation[i]) * dPart;
      }

      let dLength = Result.dq4Rotation.iter ().map (|d| d * d).sum::<f64> ().sqrt ();

      for i in 0 .. 4
      {
         Result.dq4Rotation[i] /= dLength;
      }
   }

   Result
}

sneeze::instance! (SHARED);
