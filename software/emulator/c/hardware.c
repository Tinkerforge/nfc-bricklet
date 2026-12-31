#include "sim.h"

#include "configs/config.h"
#include "configs/config_pn7150.h"

#include "xmc_gpio.h"

#include "communication.h"
#include "pn7150.h"

extern PN7150 pn7150;

uint16_t i2c_max_timeout = 2000;

// About the time the PN7150 needs to search for tags
uint32_t sim_get_task_interval(void) {
	return 100;
}

void Sleep(unsigned int ms) {
	(void)ms;
}

void sim_init(void) {
	communication_init();
	pn7150_init();
}

void sim_tick(void) {
	communication_tick();
	pn7150_tick();
}

uint8_t sim_get_mode(void) {
	return pn7150.mode;
}

bool sim_is_led_on(void) {
	return !XMC_GPIO_GetInput(PN7150_DETECT_LED_PIN);
}
