target remote localhost:1234
set logging file snapshot.dlog
set logging on

break *0x805c
commands
  silent
  printf "serial_write_string hit \n"
  info registers
  dump binary memory /tmp/ram_snap.bin 0x0 0x100000
  continue
end
continue
