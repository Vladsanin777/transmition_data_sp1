savedcmd_transmition_data_sp1_c.mod := printf '%s\n'   c/main.o | awk '!x[$$0]++ { print("./"$$0) }' > transmition_data_sp1_c.mod
