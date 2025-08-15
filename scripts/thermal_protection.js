// ===== CONFIG =====
let tC_max = 90.0;   // °C: turn OFF above this
let tC_min = 80.0;   // °C: turn ON below this (LOW_C < HIGH_C)
let poll_ms = 30_000; // how often to check, in ms
let hour_start = 8;  // active from this hour (inclusive)
let hour_end = 16;   // active until this hour (exclusive)

function set_power(power) {
  Shelly.call("Switch.Set", { id: 0, on: power }, function(res, code, msg) {
    if (code !== 0) print("Switch.Set error:", msg);
  });
}

function check() {
  let now = new Date();
  let hour = now.getHours();

  if (hour >= hour_start && hour < hour_end) {
    // Within allowed hours → temperature control logic
    let status = Shelly.getComponentStatus("switch:0");
    let tC = status.temperature.tC;
    let power = status.output;

    if (tC > tC_max && power) {
      print("Temp", tC, "°C > MAX", tC_max, "→ turning OFF");
      set_power(false);
    } else if (tC < tC_min && !power) {
      print("Temp", tC, "°C < MIN", tC_min, "→ turning ON");
      set_power(true);
    } else {
      // print("Temp", tC, "°C — no action");
    }
  } else {
    // Outside allowed hours → force OFF
    let power = Shelly.getComponentStatus("switch:0").output;
    if (power) {
      print("Outside schedule (", hour, "h) → turning OFF");
      set_power(false);
    } else {
      print("Outside schedule (", hour, "h) — already OFF");
    }
  }
}

// Start periodic check
Timer.set(poll_ms, true, check);

// Optional: run immediately at script start
check();