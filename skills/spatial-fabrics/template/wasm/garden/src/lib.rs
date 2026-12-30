#![allow(non_snake_case, non_camel_case_types)]

use std::cell::RefCell;
use std::collections::HashMap;

use nanoserde::DeJson;
use sneeze::*;

const SCOPE: eSNEEZE_ABI_SILO_SCOPE = eSNEEZE_ABI_SILO_SCOPE::kSNEEZE_ABI_SILO_SCOPE_PERMANENT_CONTAINER;

#[derive(DeJson)]
struct SERVICE { sConnect: String }

struct STATE
{
   pPanel:   NODE,
   pSocket:  Option<SOCKET>,
   sConnect: Option<String>,
   nCount:   i64,
}

// One module instance serves every fabric in its container: key state by Index.
thread_local! { static STATES: RefCell<HashMap<u64, STATE>> = RefCell::new (HashMap::new ()); }

struct GARDEN;

impl INSTANCE for GARDEN
{
   fn Open (pHost: &HOST)
   {
      let mut pRootObject = SNEEZE_ABI_MAPOBJECT::Physical ();
      pRootObject.Name ("Stool").Reference ("assets/Stool.glb").Bound (0.3, 0.32, 0.43);
      let pRoot = pHost.Fabric ().Node_Root (&pRootObject);

      let mut pPanelObject = SNEEZE_ABI_MAPOBJECT::Panel ();
      pPanelObject.Parent (pRoot.Class (), pRoot.ObjectIx ()).Name ("Panel").Position (0.0, 0.0, 0.55).Bound (0.0, 0.64, 0.36);
      let pPanel = pHost.Fabric ().Node_Open (&pPanelObject);

      if pPanel.IsValid ()
      {
         let nCount   = pHost.Storage ().Get (SCOPE, "nCount").and_then (|sJson| sJson.parse ().ok ()).unwrap_or (0);
         let sConnect = pHost.Services ().Get ("Live").and_then (|sJson| SERVICE::deserialize_json (&sJson).ok ()).map (|Service| Service.sConnect);

         let mut State = STATE { pPanel, pSocket: None, sConnect, nCount };
         Draw (&State);
         Connect (pHost, &mut State);
         STATES.with (|States| States.borrow_mut ().insert (pHost.Index (), State));
      }
      else
      {
         pHost.Console ().Error ("garden: the panel was refused");
      }
   }

   fn Close (pHost: &HOST)
   {
      STATES.with (|States| States.borrow_mut ().remove (&pHost.Index ()));
   }

   fn Pointer (pHost: &HOST, sId: &str)
   {
      if sId == "more"
      {
         With_State (pHost, |pState|
         {
            pState.nCount += 1;
            pHost.Storage ().Set (SCOPE, "nCount", &pState.nCount.to_string ());
            Draw (pState);

            if let Some (pSocket) = &pState.pSocket
            {
               pSocket.Send_Text ("{\"sAction\":\"click\"}");
            }
         });
      }
   }

   fn Socket_Received (pHost: &HOST, pSocket: SOCKET, _bBinary: bool, _nSize: i64)
   {
      let sText = pSocket.Recv_Text ();     // always take the message
      pHost.Console ().Log (&sText);
   }

   // Runs after a failure too.
   fn Socket_Closed (pHost: &HOST, pSocket: SOCKET, _nCode: i32, _bClean: bool)
   {
      pSocket.Free ();
      With_State (pHost, |pState| pState.pSocket = None);
      pHost.Timer ().Set (3000, eSNEEZE_ABI_TIMER_UNIT::kSNEEZE_ABI_TIMER_UNIT_MS, 1);
   }

   fn Timer (pHost: &HOST, _twTimerIx: u64, _qwParam: u64)
   {
      With_State (pHost, |pState| Connect (pHost, pState));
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
   if let Some (sConnect) = &pState.sConnect
   {
      let pSocket = pHost.Network ().Socket_Open (sConnect);

      if pSocket.IsValid ()
      {
         pState.pSocket = Some (pSocket);
      }
   }
}

fn Draw (pState: &STATE)
{
   const STYLE: &str = "
      body  { display: block; width: 100%; height: 100%; font-family: Inter; color: #E9EEF6; }
      #card { display: block; box-sizing: border-box; width: 100%; height: 100%; padding: 32dp; background-color: #16191EE6; text-align: center; }
      #text { display: block; font-size: 96dp; }
      #more { display: inline-block; padding: 16dp 60dp; margin-top: 32dp; font-size: 48dp; background-color: #2F6FED; border-radius: 14dp; }
   ";

   pState.pPanel.Panel_Set (&format! (
      "<rml><head><style>{}</style></head><body><div id=\"card\"><div id=\"text\">{}</div><div id=\"more\">+1</div></div></body></rml>",
      STYLE, pState.nCount
   ));
}

sneeze::instance! (GARDEN);
