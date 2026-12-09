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

/* Public field/order reduction fixtures: (m-1)*(m-2) mod m == 2. */
static void qualify_modulus(const uint32_t m[8]) {
    uint32_t x[8], y[8], out[8] = {0};
    const uint32_t expected[8] = {2};
    memcpy(x, m, sizeof(x));
    memcpy(y, m, sizeof(y));
    x[0] -= 1;
    y[0] -= 2;
    bn_mult_mod_EX();
    curve_modular_mul(m, x, y, out, CURVE_256);
    if (memcmp(out, expected, sizeof(out)) != 0)
        baobab_vendor_fault(11, 1);
}
static void qualify_field_mul(void) {
    const uint32_t p[8] = {0xfffffc2f,0xfffffffe,0xffffffff,0xffffffff,
        0xffffffff,0xffffffff,0xffffffff,0xffffffff};
    qualify_modulus(p);
}
static void qualify_order_mul(void) {
    const uint32_t n[8] = {0xd0364141,0xbfd25e8c,0xaf48a03b,0xbaaedce6,
        0xfffffffe,0xffffffff,0xffffffff,0xffffffff};
    qualify_modulus(n);
}
int baobab_qualify_field_mul(uint32_t *stage, uint32_t *status) {
    return baobab_vendor_run(qualify_field_mul, stage, status);
}
int baobab_qualify_order_mul(uint32_t *stage, uint32_t *status) {
    return baobab_vendor_run(qualify_order_mul, stage, status);
}

/* Public inversion fixture: inverse(m-1) mod m == m-1. */
static void qualify_inverse(const uint32_t m[8]) {
    uint32_t x[8], out[8] = {0};
    memcpy(x, m, sizeof(x));
    x[0] -= 1;
    bn_mult_mod_EX();
    if (bn_inv_mod(x, m, 8, 8, out) != 0)
        baobab_vendor_fault(12, 1);
    if (memcmp(out, x, sizeof(out)) != 0)
        baobab_vendor_fault(12, 2);
}
static void qualify_field_inverse(void) {
    const uint32_t p[8] = {0xfffffc2f,0xfffffffe,0xffffffff,0xffffffff,
        0xffffffff,0xffffffff,0xffffffff,0xffffffff};
    qualify_inverse(p);
}
static void qualify_order_inverse(void) {
    const uint32_t n[8] = {0xd0364141,0xbfd25e8c,0xaf48a03b,0xbaaedce6,
        0xfffffffe,0xffffffff,0xffffffff,0xffffffff};
    qualify_inverse(n);
}
int baobab_qualify_field_inverse(uint32_t *stage, uint32_t *status) {
    return baobab_vendor_run(qualify_field_inverse, stage, status);
}
int baobab_qualify_order_inverse(uint32_t *stage, uint32_t *status) {
    return baobab_vendor_run(qualify_order_inverse, stage, status);
}
