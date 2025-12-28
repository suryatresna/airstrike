# 🛩️ AirFighter - Minimalist 3D Combat Simulator

A sleek, minimalist 3D air combat game built with the Bevy engine in Rust. Engage in intense aerial battles with laser weaponry, collect points, and challenge yourself against increasingly difficult AI enemies.

## ✨ Features

### 🎮 Core Gameplay
- **3D Flight Combat**: Navigate through 3D airspace in minimalist cubic-style graphics
- **Laser Weapon System**: Precision laser beam targeting for clean, futuristic combat
- **Dynamic Ammunition**: Reload mechanics that add tactical depth to combat
- **AI Enemy Encounters**: Battle against intelligent bot enemies with varying behaviors

### 📊 Progression System
- **Point Collection**: Earn points from every successful enemy engagement
- **Dynamic Difficulty**: Game difficulty scales automatically based on your accumulated points
- **Leaderboard**: Track your high scores and compete for the top position
- **Level Progression**: Experience increasingly challenging combat scenarios

### 🎯 Combat Features
- **Precision Targeting**: Lock onto enemy aircraft for accurate laser strikes
- **Strategic Reloading**: Manage ammunition reserves during intense firefights
- **Score Multipliers**: Higher difficulty levels yield greater point rewards
- **Enemy Variety**: Face different types of AI opponents as you progress

## 🚀 Getting Started

### Prerequisites
- Rust (latest stable version)
- Cargo package manager
- For iOS: macOS with Xcode installed

### Installation

1. **Clone the repository**
   ```bash
   git clone https://github.com/suryatresna/airfigther.git
   cd airfigther
   ```

2. **Build the game**
   ```bash
   # Desktop (quick start)
   cargo build --release

   # Or use Makefile
   make build      # Debug build
   make release    # Release build
   ```

3. **Run the game**
   ```bash
   # Desktop
   cargo run --release

   # Or use Makefile
   make run
   ```

### 📱 iOS Build

Building for iOS is simple with the included Makefile:

```bash
# One-time setup
make ios-setup

# Build for iOS device
make ios-build

# Build for iOS Simulator
make ios-sim

# See all commands
make help
```

For detailed iOS build instructions, see [iOS_BUILD.md](iOS_BUILD.md)

## 🎯 How to Play

### Basic Controls
- **Flight Navigation**: Use arrow keys or WASD to maneuver your aircraft
- **Laser Fire**: Space bar or left mouse click to fire laser beams
- **Reload**: R key to reload ammunition
- **Targeting**: Mouse movement for precision aiming

### Game Mechanics

#### Combat System
- Engage enemy aircraft using your laser weapon system
- Each successful hit earns points based on enemy type and difficulty
- Manage your ammunition carefully - reloading takes time and leaves you vulnerable

#### Scoring System
- **Base Points**: Standard points for each enemy destroyed
- **Difficulty Multiplier**: Higher levels provide bonus multipliers
- **Accuracy Bonus**: Additional points for precise shooting
- **Survival Bonus**: Points for extended survival times

#### Difficulty Progression
- Game automatically increases difficulty as you accumulate points
- Higher levels feature:
  - Faster, more agile enemies
  - Increased enemy spawn rates
  - Enhanced enemy AI behavior
  - Reduced ammunition capacity

## 📈 Leaderboard System

Track your performance with the integrated scoring system:

- **Current Session Score**: Real-time point tracking
- **Personal Best**: Your highest achieved score
- **Global Leaderboard**: Compete with other pilots (future feature)
- **Statistics**: Track accuracy, survival time, and enemy types defeated

## 🛠️ Technical Details

### Built With
- **Bevy Engine**: Modern, data-driven game engine for Rust
- **Rust**: Systems programming language ensuring memory safety and performance
- **3D Graphics**: Minimalist cubic-style rendering for optimal performance

### Performance Features
- Efficient entity-component-system (ECS) architecture
- Optimized rendering for smooth 60+ FPS gameplay
- Low memory footprint for extended play sessions
- Cross-platform compatibility

## 🎨 Design Philosophy

### Minimalist Aesthetics
- Clean, geometric aircraft designs
- Focused color palette for clarity
- Smooth animations with purposeful visual effects
- Distraction-free UI for immersive gameplay

### Gameplay Focus
- Pure skill-based combat mechanics
- No unnecessary complexity or feature bloat
- Immediate action with progressive challenge
- Rewarding precision and tactical thinking

## 🔧 Development

### Project Structure
```
airfigther/
├── assets/              # Game assets
│   ├── aircraft_1.gltf  # 3D aircraft model
│   └── buffer.bin       # Model geometry data
├── src/
│   ├── main.rs         # Desktop entry point
│   ├── lib.rs          # iOS entry point
│   └── game.rs         # Core game logic
├── Cargo.toml          # Project dependencies
├── Makefile            # Build automation
├── README.md           # This file
└── iOS_BUILD.md        # iOS build guide
```

### Makefile Commands

The project includes a comprehensive Makefile for easy building:

**Desktop Development:**
- `make build` - Build debug version
- `make run` - Build and run the game
- `make release` - Build optimized release
- `make clean` - Clean build artifacts

**iOS Development:**
- `make ios-setup` - One-time iOS toolchain setup
- `make ios-build` - Build for iOS device
- `make ios-sim` - Build for iOS Simulator
- `make xcode` - Generate Xcode project

**Code Quality:**
- `make check` - Run cargo check
- `make fmt` - Format code
- `make clippy` - Run linter
- `make test` - Run tests

Run `make help` to see all available commands.

### Contributing
1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Future Enhancements
- [ ] Multiplayer combat modes
- [ ] Custom aircraft skins
- [ ] Power-up collectibles
- [ ] Campaign mode with story
- [ ] Advanced AI behavior patterns
- [ ] Procedurally generated levels

## 📊 Game Statistics

Track your improvement with detailed statistics:
- **Total Enemies Defeated**: Cumulative enemy count
- **Accuracy Percentage**: Hit-to-shot ratio
- **Average Survival Time**: Time alive per session
- **Highest Level Reached**: Maximum difficulty achieved
- **Total Points Earned**: Lifetime point accumulation

## 🏆 Achievements

Unlock achievements as you master the skies:
- **First Blood**: Destroy your first enemy
- **Ace Pilot**: Achieve 90% accuracy in a session
- **Survivor**: Survive for 5 minutes in high difficulty
- **Point Master**: Reach 10,000 total points
- **Level Champion**: Reach maximum difficulty level

## 📝 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🤝 Acknowledgments

- Bevy community for the excellent game engine
- Rust community for the powerful programming language
- Contributors and testers who help improve the game

## 📞 Support

If you encounter issues or have suggestions:
- Open an issue on GitHub
- Check existing documentation
- Join the community discussions

---

**Enjoy your flights, pilot! May your aim be true and your reflexes sharp.** ✈️

