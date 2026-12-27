################################################################################
# micro T-Kernel 3.00.03  makefile
################################################################################

OBJS += \
./mtkernel_3/device/ser/ser.o 

C_DEPS += \
./mtkernel_3/device/ser/ser.d 


# Each subdirectory must supply rules for building sources it contributes
mtkernel_3/device/ser/%.o: ../device/ser/%.c
	@echo 'Building file: $<'
	$(GCC) $(CFLAGS) -D$(TARGET) $(INCPATH) -MF"$(@:%.o=%.d)" -MT"$(@)" -c -o "$@" "$<"
	@echo 'Finished building: $<'
	@echo ' '


ifeq ($(TARGET), _IOTE_RZA2M_)
-include mtkernel_3/device/ser/sysdepend/rza2m/subdir.mk
endif
