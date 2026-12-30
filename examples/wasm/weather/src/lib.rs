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
// weather.wasm - shows an answer from a web API on a panel.
//
// Asks Open-Meteo for the weather at the place named in the fabric, at
// Data.Place, and asks again every 15 minutes.
//
// Build, from this folder:
//    cargo build --target wasm32-unknown-unknown --release --target-dir target
// Output: target/wasm32-unknown-unknown/release/weather.wasm
// ---------------------------------------------------------------------------

#![allow(non_snake_case, non_camel_case_types)]

use std::cell::RefCell;
use std::collections::HashMap;

use nanoserde::DeJson;
use sneeze::*;

const API_URL:    &str = "https://api.open-meteo.com/v1/forecast";
const TIMEOUT_MS: i32  = 15 * 1000;
const REFRESH_MS: i32  = 15 * 60 * 1000;    // the service has new figures this often
const RETRY_MS:   i32  = 90 * 1000;         // more than a minute: see Ask

// Data.Place in the fabric.
#[derive(DeJson)]
struct PLACE
{
   sName:      String,
   dLatitude:  f64,
   dLongitude: f64,
}

// The part of the answer this module uses. Other keys are ignored.
#[derive(DeJson)]
struct ANSWER
{
   current: CURRENT,
}

#[derive(DeJson)]
struct CURRENT
{
   temperature_2m:     f64,
   wind_speed_10m:     f64,
   wind_direction_10m: f64,
}

struct STATE
{
   Place:  PLACE,
   pPanel: NODE,
}

thread_local!
{
   static STATES: RefCell<HashMap<u64, STATE>> = RefCell::new (HashMap::new ());
}

struct WEATHER;

impl INSTANCE for WEATHER
{
   fn Open (pHost: &HOST)
   {
      let pPlace = pHost.Data ().Get ("Place").and_then (|sJson| PLACE::deserialize_json (&sJson).ok ());

      match pPlace
      {
         Some (Place) =>
         {
            let mut pPanelObject = SNEEZE_ABI_MAPOBJECT::Panel ();
            pPanelObject.Name ("Weather").Bound (0.0, 1.6, 0.9);

            let pPanel = pHost.Fabric ().Node_Root (&pPanelObject);
            let State  = STATE { Place, pPanel };

            Draw (&State, "...", "Asking for the weather");
            Ask (pHost, &State);

            STATES.with (|States| States.borrow_mut ().insert (pHost.Index (), State));
         }
         None =>
         {
            pHost.Console ().Error ("weather: Data.Place needs sName, dLatitude, and dLongitude");
         }
      }
   }

   fn Close (pHost: &HOST)
   {
      STATES.with (|States| States.borrow_mut ().remove (&pHost.Index ()));
   }

   // bSuccess means that the server answered. It may have answered "no", so the
   // status is checked as well.
   fn Request (pHost: &HOST, pRequest: REQUEST, bSuccess: bool)
   {
      let mut pAnswer = None;

      if bSuccess  &&  pRequest.Status () == 200
      {
         pAnswer = ANSWER::deserialize_json (&pRequest.Text ()).ok ();
      }

      if pAnswer.is_none ()
      {
         pHost.Console ().Error (&format! ("weather: no usable answer: status {} {}", pRequest.Status (), pRequest.Error ()));
      }

      pRequest.Close ();

      With_State (pHost, |pState| Show (pState, &pAnswer));

      let nWait = if pAnswer.is_some () { REFRESH_MS } else { RETRY_MS };

      pHost.Timer ().Set (nWait, eSNEEZE_ABI_TIMER_UNIT::kSNEEZE_ABI_TIMER_UNIT_MS, 0);
   }

   fn Timer (pHost: &HOST, _twTimerIx: u64, _qwParam: u64)
   {
      With_State (pHost, |pState| Ask (pHost, pState));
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

// The browser keeps the answer to every GET, even an error, and gives it again
// for the same URL. The minute at the end makes the URL new once a minute. The
// service ignores it.
fn Ask (pHost: &HOST, pState: &STATE)
{
   let nMinute = pHost.Chrono ().Ut () / 60000;
   let sUrl    = format! (
      "{}?latitude={}&longitude={}&current=temperature_2m,wind_speed_10m,wind_direction_10m&t={}",
      API_URL, pState.Place.dLatitude, pState.Place.dLongitude, nMinute
   );

   let pRequest = pHost.Network ().Request_Open (eSNEEZE_ABI_REQUEST_VERB::kSNEEZE_ABI_REQUEST_VERB_GET, &sUrl);

   if pRequest.IsValid ()
   {
      pRequest.Header_Set ("Accept", "application/json");
      pRequest.Timeout_Set (TIMEOUT_MS);
      pRequest.Send ();
   }
   else
   {
      pHost.Console ().Error ("weather: the browser refused the request");
   }
}

fn Show (pState: &STATE, pAnswer: &Option<ANSWER>)
{
   match pAnswer
   {
      Some (Answer) =>
      {
         let Current = &Answer.current;

         Draw (
            pState,
            &format! ("{:.0}\u{B0}C", Current.temperature_2m),
            &format! ("Wind {:.0} km/h from the {}", Current.wind_speed_10m, Compass (Current.wind_direction_10m))
         );
      }
      None => Draw (pState, "?", "No answer. Trying again soon."),
   }
}

fn Compass (dDegrees: f64) -> &'static str
{
   const NAMES: [&str; 8] = [ "north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west" ];

   NAMES[(dDegrees / 45.0).round ().rem_euclid (8.0) as usize]
}

// A page is 512dp tall, and a line of text takes about 1.2 times its font size.
// Here that is 36 + 68 + 218 + 53 + 49 + 36 = 460dp, so everything fits.
fn Draw (pState: &STATE, sLarge: &str, sSmall: &str)
{
   const STYLE: &str = "
      body    { display: block; width: 100%; height: 100%; font-family: Inter; color: #E9EEF6; }
      #card   { display: block; box-sizing: border-box; width: 100%; height: 100%; padding: 36dp; background-color: #16191EE6; border-radius: 40dp; text-align: center; }
      #place  { display: block; font-size: 56dp; }
      #large  { display: block; font-size: 180dp; }
      #small  { display: block; font-size: 44dp; }
      #credit { display: block; margin-top: 20dp; font-size: 24dp; color: #9AA6B8; }
   ";

   pState.pPanel.Panel_Set (&format! (
      "<rml><head><style>{}</style></head><body><div id=\"card\"><div id=\"place\">{}</div><div id=\"large\">{}</div><div id=\"small\">{}</div><div id=\"credit\">Weather data by Open-Meteo.com</div></div></body></rml>",
      STYLE, Escape (&pState.Place.sName), sLarge, sSmall
   ));
}

// Text from outside the module must not be read as part of the page.
fn Escape (sText: &str) -> String
{
   sText.replace ('&', "&amp;").replace ('<', "&lt;").replace ('>', "&gt;")
}

sneeze::instance! (WEATHER);
