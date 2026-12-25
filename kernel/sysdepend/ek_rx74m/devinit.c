/*
 *----------------------------------------------------------------------
 *    micro T-Kernel 3.00.09.B0
 *
 *    Copyright (C) 2026 by Ken Sakamura.
 *    This software is distributed under the T-License 2.2.
 *----------------------------------------------------------------------
 *
 *    Released by TRON Forum(http://www.tron.org) at 2026/12.
 *
 *----------------------------------------------------------------------
 */

#include <sys/machine.h>
#ifdef EK_RX74M
/*
 *	devinit.c (EK-RX74M)
 *	Device-Dependent Initialization
 */

#include <config.h>
#include <tk/tkernel.h>
#include <sys/sysdef.h>
#include <tm/tmonitor.h>
#include <config_device.h>

#if USE_SDEV_DRV && (DEVCNF_USE_ADC || DEVCNF_USE_SER || DEVCNF_USE_IIC)
#include <tk/device.h>
#endif

#include "kernel.h"
#include "sysdepend.h"

/* ------------------------------------------------------------------------ */

/*
 * Initialization before micro T-Kernel starts
 */

EXPORT ER knl_init_device( void )
{
	return E_OK;
}

/* ------------------------------------------------------------------------ */
/*
 * Start processing after T-Kernel starts
 *	Called from the initial task contexts.
 */
EXPORT ER knl_start_device( void )
{
#if USE_SDEV_DRV && (DEVCNF_USE_ADC || DEVCNF_USE_SER || DEVCNF_USE_IIC)	/* Use sample driver */
	ER	err;

	/* A/D Converter "adca" */
	#if DEVCNF_USE_ADC
		err = dev_init_adc(0);
		if(err < E_OK) {
			return err;
		}
	#endif

	/* RSCI1 "serb" */
	#if DEVCNF_USE_SER
		err = dev_init_ser(1);
		if(err < E_OK) return err;
	#endif

	/* RIIC0 "iica" */
	#if DEVCNF_USE_IIC
		err = dev_init_i2c(0);
		if(err < E_OK) {
			return err;
		}
	#endif

#endif

	return E_OK;
}

#if USE_SHUTDOWN
/* ------------------------------------------------------------------------ */
/*
 * System finalization
 *	Called just before system shutdown.
 *	Execute finalization that must be done before system shutdown.
 */
EXPORT ER knl_finish_device( void )
{
	return E_OK;
}

#endif /* USE_SHUTDOWN */

#endif /* EK_RX74M */
