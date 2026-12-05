//! Holds one city in memory, runs the simulation on a thread of its own, and serves the web
//! client over HTTP and a WebSocket. Windows-specific code belongs in a platform module here, so
//! that everything else builds and is tested on Linux.
