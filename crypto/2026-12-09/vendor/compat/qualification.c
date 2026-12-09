/* Compile review only. Requires audited exclusive hardware ownership. */
#include <stdint.h>
#include <string.h>
#include "pke_curve.h"
#include "bounded_wait.h"

extern void baobab_vendor_log_stage(uint32_t stage);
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
    baobab_vendor_log_stage(1);
    bn_mult_mod_EX();
    baobab_vendor_log_stage(2);
    if (!ecc_init(0, SECP256K1)) baobab_vendor_fault(9, 1);
    baobab_vendor_log_stage(3);
    ecc_PointMul_Base((const uint8_t *)scalar, out, CURVE_256);
    baobab_vendor_log_stage(4);
    if (memcmp(out, expected, sizeof(out)) != 0)
        baobab_vendor_fault(9, 2);
    baobab_vendor_log_stage(5);
}

/* Never call before preflight, cache initialization and resource audit. */
int baobab_qualify_three_g(uint32_t *stage, uint32_t *status) {
    return baobab_vendor_run(qualify_three_g, stage, status);
}

/* Full-width public fixture, independently generated in hal/pke_fixture.rs.
 * Each sample includes curve initialization, not just scalar multiplication.
 * Caller must first pass 3G qualification and retain the same serialized owner.
 */
static void qualify_full_scalar(void) {
    const uint32_t scalar[8] = {
        0x67df5da4, 0x0bfec43b, 0xcbcb3fd2, 0xc4d12de0,
        0x3b795ad2, 0x4f2e7a7e, 0x2c738533, 0x80db5a9d
    };
    const uint32_t expected[16] = {
        0x5f275dcb, 0x19063c68, 0xaf6a309d, 0x9b91cee5,
        0x777ac138, 0xf69a67dd, 0x9f246de3, 0xa48cbc27,
        0xb6d29bb2, 0xc4bb228a, 0x3f187ef0, 0x6e3ac50a,
        0x8989c675, 0x4fd4eb57, 0x3c905da0, 0xe473376c
    };
    uint32_t out[16] = {0};
    bn_mult_mod_EX();
    if (!ecc_init(0, SECP256K1)) baobab_vendor_fault(10, 1);
    ecc_PointMul_Base((const uint8_t *)scalar, out, CURVE_256);
    if (memcmp(out, expected, sizeof(out)) != 0)
        baobab_vendor_fault(10, 2);
}
int baobab_qualify_full_scalar(uint32_t *stage, uint32_t *status) {
    return baobab_vendor_run(qualify_full_scalar, stage, status);
}
