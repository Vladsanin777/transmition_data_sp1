savedcmd_transmition_data_sp1_c.o := ld.lld -m elf_x86_64 --fatal-warnings -z noexecstack   -r -o transmition_data_sp1_c.o @transmition_data_sp1_c.mod  ; /home/vlad/rust-linux/tools/objtool/objtool --hacks=jump_label --hacks=noinstr --hacks=skylake --ibt --orc --retpoline --rethunk --static-call --uaccess --prefix=16  --link  --module transmition_data_sp1_c.o

transmition_data_sp1_c.o: $(wildcard /home/vlad/rust-linux/tools/objtool/objtool)
