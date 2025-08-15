# ShellyGuard

ShellyGuard monitors and controls a Shelly device's temperature and toggles the output accordingly (suitable for large loads or confined boxes).

## Features

- Monitors device temperature.
- Automatically turns the device **ON** or **OFF** based on thresholds.
- Logs actions and decisions.

## Usage
1. Clone the repository and navigate to the project directory:
   ```bash
   git clone <repository-url>
   cd ShellyGuard
   ```
2. Run the application:
   ```bash
   cargo run
   ```

## Configuration

- **Temperature thresholds**:
  - Turns **OFF** above `90°C`.
  - Turns **ON** below `70°C`.
- **Polling interval**: Checks every `10 seconds`.

## Future Plans

---

Made with ❤️ by Bangy ☕