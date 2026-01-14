use sysinfo::System;

fn main() {
    // 1. Initialise the 'System' object. 
    // We strictly only need process and cpu data, but new_all() gets everything.
    let mut sys = System::new_all();

    // 2. Refresh process information. 
    // This populates the system object with the current state of processes.
    sys.refresh_all();

    // 3. Print the Header
    // We use formatted print macros to align columns.
    // PID: Process ID (Width 8)
    // MEM: Memory usage in MB (Width 10)
    // CPU: CPU usage percentage (Width 8)
    // NAME: The command/process name
    println!("{:<8} {:<10} {:<8} {:<20}", "PID", "MEM (MB)", "CPU (%)", "NAME");
    println!("{}", "-".repeat(50));

    // 4. Iterate through processes
    for (pid, process) in sys.processes() {
        // Convert memory from bytes to MB for readability
        let memory_mb = process.memory() as f64 / 1024.0 / 1024.0;
        
        // Format the output
        println!(
            "{:<8} {:<10.2} {:<8.2} {:<20}", 
            pid, 
            memory_mb, 
            process.cpu_usage(), 
            process.name().to_string_lossy()
        );
    }
}