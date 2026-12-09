/* Compile review only. Requires audited exclusive hardware ownership. */
#include <stdint.h>
#include <string.h>
#include "pke_curve.h"
#include "bounded_wait.h"

extern void baobab_vendor_log_format(const char *format);
extern int baobab_vendor_run(void (*operation)(void), uint32_t *stage, uint32_t *status);

static void qualify_three_g(void) {
    const uint32_t scalar[8] = {3};
    uint32_t out[16] = {0};
    const uint32_t expected[16] = {
        0xbce036f9, 0x8601f113, 0x836f99b0, 0xb531c845,
        0xf89d5229, 0x49344f85, 0x9258c310, 0xf9308a01,
        0x84b8e672, 0x6cb9fd75, 0x34c2231b, 0x6500a999,
        0x2a37f356, 0x0fe337e6, 0x632de814, 0x388f7b0f
    };
    /* Original vendor cache workaround; remains inside C fault boundary. */
    baobab_vendor_log_format("PKE cache workaround start");
    bn_mult_mod_EX();
    baobab_vendor_log_format("PKE cache workaround complete");
    if (!ecc_init(0, SECP256K1)) baobab_vendor_fault(9, 1);
    baobab_vendor_log_format("PKE curve initialization complete");
    ecc_PointMul_Base((const uint8_t *)scalar, out, CURVE_256);
    baobab_vendor_log_format("PKE scalar multiplication complete");
    if (memcmp(out, expected, sizeof(out)) != 0)
        baobab_vendor_fault(9, 2);
}

/* Never call before preflight, cache initialization and resource audit. */
int baobab_qualify_three_g(uint32_t *stage, uint32_t *status) {
    return baobab_vendor_run(qualify_three_g, stage, status);
}
