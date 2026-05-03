savedcmd_transmition_data_sp1_rust.mod := printf '%s\n'   rust/main.o | awk '!x[$$0]++ { print("./"$$0) }' > transmition_data_sp1_rust.mod
