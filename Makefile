obj-m := transmition_data_sp1_c.o transmition_data_sp1_rust.o

transmition_data_sp1_c-y := c/main.o

transmition_data_sp1_rust-y := rust/main.o

ccflags-y := -I$(src)

PWD := "$$(pwd)"

default: all

all:
	$(MAKE) -C $(KERNEL_SRC) M=$(PWD) LLVM=1 modules

c_version:
	$(MAKE) -C $(KERNEL_SRC) M=$(PWD) LLVM=1 obj-m=transmition_data_sp1_c.o

rust_version:
	$(MAKE) -C $(KERNEL_SRC) M=$(PWD) LLVM=1 obj-m=transmition_data_sp1_rust.o

clean:
	$(MAKE) -C $(KERNEL_SRC) M=$(PWD) LLVM=1 clean
