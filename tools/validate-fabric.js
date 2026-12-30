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
// Checks a spatial fabric for the mistakes the browser skips without a message.
//
//    node validate-fabric.js <fabric.json | fabric.msf> [more files]
//
// Needs Node 18 or later and nothing else. It checks the file only: it does not
// download anything and does not verify a signature.
//
// Exit code: 0 when no file has an error, 1 when one does, 2 for wrong usage.
//
// The rules come from docs/spec/msf-fabric-file.md and docs/spec/msf-node-tree.md.
// ---------------------------------------------------------------------------

const { readFileSync } = require ("node:fs");

// --- What the browser knows ----------------------------------------------------

const CELESTIAL =
[
   "universe", "supercluster", "galaxy-cluster", "galaxy", "galaxy-sector", "nebula", "star-cluster", "black-hole", "star-system", "star",
   "planet-system", "planet", "moon-system", "moon", "debris-system", "debris", "satellite-system", "satellite", "transport", "surface",
];
const TERRESTRIAL = [ "mantle", "water", "land", "country", "territory", "state", "county", "city", "community", "sector", "parcel" ];
const BODY        = [ "star", "planet", "moon", "debris", "satellite" ];
const NEST        =
[
   "supercluster", "galaxy-cluster", "star-cluster", "galaxy-sector", "star-system", "planet-system", "moon-system", "debris-system", "satellite-system",
   "territory", "state", "county", "city", "community", "sector",
];

const SUBTYPE =
{
   "surface":       [ "cartesian", "cylindrical", "geodetic" ],
   "mantle":        [ "cartesian", "cylindrical", "geodetic" ],
   "debris":        [ "ring", "comet", "asteroid" ],
   "debris-system": [ "ring", "comet", "asteroid" ],
   "water":         [ "ocean", "sea" ],
};

const number  = (v) => typeof v === "number";
const text    = (v) => typeof v === "string";
const whole   = (v) => Number.isInteger (v);
const flag    = (v) => v === 0  ||  v === 1;
const array   = (n) => (v) => Array.isArray (v)  &&  v.length === n  &&  v.every (number);
const colour  = (v) => (text (v)  &&  /^(#|0x)?[0-9a-fA-F]{6}$/.test (v))  ||  (whole (v)  &&  v >= 0  &&  v <= 0xFFFFFF);
const plain   = (v) => text (v)  &&  /^[0-9a-fA-F]{6}$/.test (v);
const group   = (v) => v !== null  &&  typeof v === "object"  &&  !Array.isArray (v);
const choice  = (...a) => (v) => a.includes (v);

const RULE =
{
   any:      [ () => true,  "any value" ],
   number:   [ number,      "a number" ],
   text:     [ text,        "a string" ],
   whole:    [ whole,       "a whole number" ],
   flag:     [ flag,        "0 or 1" ],
   a3:       [ array (3),   "an array of 3 numbers" ],
   a4:       [ array (4),   "an array of 4 numbers" ],
   colour:   [ colour,      "a colour such as \"FFAA50\"" ],
   plain:    [ plain,       "six hexadecimal digits with no # in front" ],
   group:    [ group,       "an object" ],
   list:     [ Array.isArray, "an array" ],
   bool:     [ (v) => typeof v === "boolean", "true or false" ],
};

const NODE_KEYS =
{
   sType: "text", sSubtype: "text", twObjectIx: "whole", wsName: "text", bFiction: "flag", sAttachment: "text", Resource: "group",
   dp3Position: "a3", dq4Rotation: "a4", dd3Scale: "a3", dd3Bound: "a3", Cut: "group", aChild: "list",
};
const CELESTIAL_KEYS =
{
   Orbit: "group", Spin: "group", Ring: "group", dv3Precession: "a3", fMass: "number", fGravity: "number", fBrightness: "number",
   fReflectivity: "number", fTemperature: "number", rgbColor: "colour",
};
const LIGHT_KEYS = { fBrightness: "number", rgbColor: "colour", fAngleOpening: "number", fAngleFalloff: "number" };
const PANEL_KEYS = { nWidth: "whole", nHeight: "whole", bDensity: "whole", sBillboard: "text", sFilter: "text" };

const GROUP_KEYS =
{
   Resource: { sReference: "text", sName: "text", qwResource: "whole", aSupplementary: "list" },
   Orbit:    { dA: "number", dB: "number", dttxPeriod: "whole", dttxOrigin: "whole", d3Precession: "a3", dv3Axis: "a3" },
   Spin:     { dttxPeriod: "whole", dttxOrigin: "whole" },
   Ring:     { dInner: "number", dOuter: "number" },
   Cut:      { aRing: "list", aRing_Inner: "list", dMin: "number", dMax: "number" },
};

const OLD_NODE_KEYS = [ "Head", "Name", "Type", "Owner", "Transform", "Tilt", "Bound", "Properties", "aChildren", "Children" ];

const PRIMARY_KEYS =
{
   Camera:        { dp3Position: "a3", dq4Rotation: "a4", fZoom: "number" },
   Ambient:       { fBrightness: "number", rgbColor: "plain" },
   Directional:   { fBrightness: "number", rgbColor: "plain", dq4Rotation: "a4" },
   Celestial:     { fSpread: "number", fTimeScale: "number", fTrailLength: "number", ttNow: "whole", sNow: "text" },
   rgbBackground: "plain",
};

// --- Reporting -------------------------------------------------------------------

class REPORT
{
   constructor ()
   {
      this.aError   = [];
      this.aWarning = [];
      this.nNode    = 0;
   }

   Error   (sWhere, sText) { this.aError.push   (`${sWhere}: ${sText}`); }
   Warning (sWhere, sText) { this.aWarning.push (`${sWhere}: ${sText}`); }
}

// The known name closest to a misspelled one, or "" when none is within nMax edits.
function Closest (sKey, asKnown, nMax = 2)
{
   let sBest = "";
   let nBest = nMax + 1;

   for (const sKnown of asKnown)
   {
      const a = sKey.toLowerCase ();
      const b = sKnown.toLowerCase ();
      let an = Array.from ({ length: b.length + 1 }, (_, n) => n);

      for (let i = 1; i <= a.length; i++)
      {
         const anNext = [ i ];

         for (let j = 1; j <= b.length; j++)
            anNext[j] = Math.min (an[j] + 1, anNext[j - 1] + 1, an[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));

         an = anNext;
      }

      if (an[b.length] < nBest)
      {
         nBest = an[b.length];
         sBest = sKnown;
      }
   }

   return sBest;
}

function Keys_Check (jObject, Known, sWhere, Report)
{
   for (const [sKey, jValue] of Object.entries (jObject))
   {
      const sRule = Known[sKey];

      if (sRule === undefined)
      {
         const sClose = Closest (sKey, Object.keys (Known));

         Report.Error (sWhere, `unknown key "${sKey}", which the browser ignores${sClose ? `. Did you mean "${sClose}"?` : ""}`);
      }
      else if (text (sRule)  &&  !RULE[sRule][0] (jValue))
         Report.Error (`${sWhere}.${sKey}`, `must be ${RULE[sRule][1]}`);
   }
}

function Rotation_Check (jValue, sWhere, Report)
{
   if (array (4) (jValue)  &&  Math.abs (Math.hypot (...jValue) - 1) > 0.01)
      Report.Error (sWhere, "is not a rotation: the squares of its four numbers must add up to 1");
}

// --- Nodes -----------------------------------------------------------------------

function Class (sType)
{
   let sResult = "physical";

   if (CELESTIAL.includes (sType))
      sResult = "celestial";
   else if (TERRESTRIAL.includes (sType))
      sResult = "terrestrial";
   else if (sType === "panel")
      sResult = "panel";
   else if (sType === "point-light"  ||  sType === "spot-light")
      sResult = "light";

   return sResult;
}

function Placement (sType, sClass, sType_Parent, sClass_Parent)
{
   let bResult = true;

   if (sClass === "celestial")
      bResult = sClass_Parent === "celestial"  &&  sType_Parent !== "surface"  &&  (CELESTIAL.indexOf (sType_Parent) < CELESTIAL.indexOf (sType)  ||  (sType === sType_Parent  &&  NEST.includes (sType)));
   else if (sClass === "terrestrial")
      bResult = sType_Parent === "surface"  ||  (sClass_Parent === "terrestrial"  &&  (TERRESTRIAL.indexOf (sType_Parent) < TERRESTRIAL.indexOf (sType)  ||  (sType === sType_Parent  &&  NEST.includes (sType))));
   else
      bResult = sType_Parent === "parcel"  ||  sClass_Parent === "physical";

   return bResult;
}

function Node_Check (jNode, sWhere, Parent, Seen, Report)
{
   Report.nNode++;

   if (!group (jNode))
   {
      Report.Error (sWhere, "must be an object");
      return;
   }

   const asOld = OLD_NODE_KEYS.filter ((sKey) => sKey in jNode);

   if (asOld.length > 0)
   {
      Report.Error (sWhere, `is in the older format (${asOld.join (", ")}). Convert the file with: Rubidium --convert-msf <old> --out <new>`);
      return;
   }

   const sType  = text (jNode.sType) ? jNode.sType : "";
   const sClass = Class (sType);
   const sLabel = text (jNode.wsName)  &&  jNode.wsName ? `${sWhere} "${jNode.wsName}"` : sWhere;
   const Extra  = sClass === "light" ? LIGHT_KEYS : sClass === "panel" ? PANEL_KEYS : sClass === "celestial" ? CELESTIAL_KEYS : {};
   const Known  = { ...NODE_KEYS, ...Extra };

   Keys_Check (jNode, Known, sLabel, Report);

   for (const sGroup of Object.keys (GROUP_KEYS))
   {
      if (group (jNode[sGroup])  &&  sGroup in Known)
         Keys_Check (jNode[sGroup], GROUP_KEYS[sGroup], `${sLabel}.${sGroup}`, Report);
   }

   if (sClass === "physical"  &&  sType)
   {
      const sClose = Closest (sType, [ ...CELESTIAL, ...TERRESTRIAL, "panel", "point-light", "spot-light" ], 1);

      if (sClose)
         Report.Warning (sLabel, `sType "${sType}" is treated as a physical object. Did you mean "${sClose}"?`);
   }

   if (text (jNode.sSubtype)  &&  !(SUBTYPE[sType] ?? []).includes (jNode.sSubtype))
      Report.Error (`${sLabel}.sSubtype`, SUBTYPE[sType] ? `must be one of ${SUBTYPE[sType].join (", ")}` : `is not used by a ${sType || "physical object"}`);

   if (text (jNode.wsName)  &&  jNode.wsName.length > 47)
      Report.Warning (`${sLabel}.wsName`, "is longer than 47 characters and will be cut");

   for (const [sKey, sUrl] of [ [ "Resource.sReference", jNode.Resource?.sReference ], [ "sAttachment", jNode.sAttachment ] ])
   {
      if (text (sUrl)  &&  Buffer.byteLength (sUrl) > 127)
         Report.Error (`${sLabel}.${sKey}`, `is ${Buffer.byteLength (sUrl)} bytes long. The browser keeps 127, so the URL will be cut and fail to load`);
   }

   Rotation_Check (jNode.dq4Rotation, `${sLabel}.dq4Rotation`, Report);

   if (array (3) (jNode.dd3Scale)  &&  jNode.dd3Scale.includes (0))
      Report.Error (`${sLabel}.dd3Scale`, "has a 0, which flattens the node to nothing");

   if (sClass === "panel")
   {
      if (!array (3) (jNode.dd3Bound)  ||  jNode.dd3Bound[1] <= 0  ||  jNode.dd3Bound[2] <= 0)
         Report.Error (`${sLabel}.dd3Bound`, "a panel needs [thickness, width, height] with a width and height above 0, or it is not drawn");
      if (jNode.sBillboard !== undefined  &&  !choice ("world", "camera", "off") (jNode.sBillboard))
         Report.Error (`${sLabel}.sBillboard`, "must be world, camera, or off");
      if (jNode.sFilter !== undefined  &&  !choice ("mipmap", "nearest", "linear") (jNode.sFilter))
         Report.Error (`${sLabel}.sFilter`, "must be mipmap, nearest, or linear");
   }
   else if (sClass === "light")
   {
      if (!(jNode.fBrightness > 0))
         Report.Warning (`${sLabel}.fBrightness`, "is missing or 0, so the light gives no light");
      if (sType === "spot-light"  &&  !(jNode.fAngleOpening > 0))
         Report.Warning (`${sLabel}.fAngleOpening`, "is missing or 0, so the cone has no width");
   }
   else if (jNode.sAttachment === undefined  &&  !array (3) (jNode.dd3Bound)  &&  sType !== "debris")
      Report.Warning (sLabel, "has no dd3Bound. The browser uses it to decide when a node is worth drawing");

   if (group (jNode.Orbit)  &&  group (jNode.Spin))
      Report.Error (sLabel, `has both Orbit and Spin; the browser keeps ${sType === "surface" ? "Spin" : "Orbit"}`);

   if (group (jNode.Orbit)  &&  array (3) (jNode.Orbit.dv3Axis)  &&  (jNode.Orbit.dv3Axis[2] < 0  ||  Math.abs (jNode.Orbit.dv3Axis.reduce ((d, v) => d + v * v, 0) - 1) > 1e-6))
      Report.Error (`${sLabel}.Orbit.dv3Axis`, "must have a length of 1 and a z of 0 or more");

   if (array (3) (jNode.dp3Position)  &&  (BODY.includes (sType)  ||  sType === "surface"  ||  group (jNode.Orbit)))
      Report.Warning (`${sLabel}.dp3Position`, "is ignored on this node");

   if (whole (jNode.twObjectIx))
   {
      const sIdentity = `${sClass} ${jNode.twObjectIx}`;

      if (jNode.twObjectIx <= 0)
         Report.Error (`${sLabel}.twObjectIx`, "must be above 0. Leave it out to have a number assigned");
      else if (Seen.has (sIdentity))
         Report.Error (`${sLabel}.twObjectIx`, `is already used by ${Seen.get (sIdentity)}; this node and everything inside it will be skipped`);
      else
         Seen.set (sIdentity, sLabel);
   }

   if (Parent  &&  !Placement (sType, sClass, Parent.sType, Parent.sClass))
      Report.Warning (sLabel, `a ${sType || "physical object"} does not belong inside a ${Parent.sType || "physical object"}. It loads today, but may not later`);

   if (Array.isArray (jNode.aChild))
   {
      if (jNode.sAttachment !== undefined  &&  jNode.aChild.length > 0)
         Report.Error (sLabel, "has both sAttachment and aChild; the attached fabric supplies what is inside");

      jNode.aChild.forEach ((jChild, n) => Node_Check (jChild, `${sWhere}.aChild[${n}]`, { sType, sClass }, Seen, Report));
   }
}

// Data may hold node trees anywhere: an object is taken for one when it looks like a node.
function Trees_Find (j, sWhere, Report, Seen)
{
   if (group (j)  &&  (text (j.sType)  ||  "aChild" in j  ||  "dp3Position" in j  ||  "Head" in j  ||  (group (j.Resource)  &&  "sReference" in j.Resource)))
      Node_Check (j, sWhere, null, Seen, Report);
   else if (Array.isArray (j))
      j.forEach ((jItem, n) => Trees_Find (jItem, `${sWhere}[${n}]`, Report, Seen));
   else if (group (j))
   {
      for (const [sKey, jItem] of Object.entries (j))
         Trees_Find (jItem, `${sWhere}.${sKey}`, Report, Seen);
   }
}

// --- The fabric --------------------------------------------------------------------

function Fabric_Check (jFabric, Report)
{
   if (!group (jFabric))
   {
      Report.Error ("fabric", "must be a JSON object");
      return;
   }

   Keys_Check (jFabric, { Container: "text", Services: "group", Modules: "list", Primary: "group", Data: "group" }, "fabric", Report);

   if (!text (jFabric.Container)  ||  !jFabric.Container)
      Report.Error ("Container", "is required");

   if (!Array.isArray (jFabric.Modules)  ||  jFabric.Modules.length === 0)
      Report.Error ("Modules", "lists no module, so the fabric will show nothing");
   else
   {
      jFabric.Modules.forEach ((jModule, n) =>
      {
         const sWhere = `Modules[${n}]`;

         if (!group (jModule)  ||  !text (jModule.sUrl)  ||  !jModule.sUrl)
            Report.Error (sWhere, "needs an sUrl");
         else
         {
            Keys_Check (jModule, { sUrl: "text", sHash: "text" }, sWhere, Report);

            if (jModule.sHash  &&  !/^(sha256-[0-9a-f]{64}|sha384-[0-9a-f]{96}|sha512-[0-9a-f]{128})$/.test (jModule.sHash))
               Report.Error (`${sWhere}.sHash`, "must be sha256-, sha384-, or sha512- and then the digest in lowercase hexadecimal");
         }
      });
   }

   if (group (jFabric.Services))
   {
      for (const [sName, jService] of Object.entries (jFabric.Services))
      {
         if (!group (jService))
            Report.Error (`Services.${sName}`, "must be an object");
      }
   }

   if (group (jFabric.Primary))
   {
      Keys_Check (jFabric.Primary, PRIMARY_KEYS, "Primary", Report);

      for (const [sKey, Known] of Object.entries (PRIMARY_KEYS))
      {
         if (sKey in jFabric.Primary  &&  !text (Known))
         {
            if (group (jFabric.Primary[sKey]))
            {
               Keys_Check (jFabric.Primary[sKey], Known, `Primary.${sKey}`, Report);
               Rotation_Check (jFabric.Primary[sKey].dq4Rotation, `Primary.${sKey}.dq4Rotation`, Report);
            }
            else
               Report.Error (`Primary.${sKey}`, "must be an object");
         }
      }

      if (group (jFabric.Primary.Directional)  &&  !group (jFabric.Primary.Ambient))
         Report.Warning ("Primary", "has Directional but no Ambient, so surfaces facing away from the light are black");
   }

   if (group (jFabric.Data))
      Trees_Find (jFabric.Data, "Data", Report, new Map ());
}

// A signed fabric is header.payload.signature, each part base64url. Its payload is
// an object whose "data" member holds the fabric, as text.
function Fabric_Read (sFile)
{
   const sText   = readFileSync (sFile, "utf8").replace (/^\uFEFF/, "").trim ();
   const asPart  = sText.split (".");
   const bSigned = !sText.startsWith ("{")  &&  asPart.length === 3;
   let   jFabric = JSON.parse (bSigned ? Buffer.from (asPart[1], "base64url").toString ("utf8") : sText);

   if (bSigned  &&  text (jFabric.data))
      jFabric = JSON.parse (jFabric.data);

   return jFabric;
}

function Main (asFile)
{
   let nResult = 0;

   if (asFile.length === 0)
   {
      console.error ("Usage: node validate-fabric.js <fabric.json | fabric.msf> [more files]");
      nResult = 2;
   }

   for (const sFile of asFile)
   {
      const Report = new REPORT ();

      try
      {
         Fabric_Check (Fabric_Read (sFile), Report);
      }
      catch (pError)
      {
         Report.Error ("file", pError.message);
      }

      for (const sText of Report.aError)
         console.log (`ERROR    ${sText}`);
      for (const sText of Report.aWarning)
         console.log (`WARNING  ${sText}`);

      console.log (`${sFile}: ${Report.nNode} node(s), ${Report.aError.length} error(s), ${Report.aWarning.length} warning(s)`);

      if (Report.aError.length > 0)
         nResult = 1;
   }

   return nResult;
}

process.exitCode = Main (process.argv.slice (2));
