#ifndef GRKIT_CONTROL_MAILBOX_H
#define GRKIT_CONTROL_MAILBOX_H
/* The mailbox of the Wi-Fi service: one request slot, with one producer (the
   Linux service) and one consumer (the App task). Neither side writes a field
   that the other side owns. The App task answers each request in one poll:
   no request waits for the card or for another task.
   Map this buffer coherently before use: a CPU barrier does not flush aliases. */
#include "abi.h"
/* The little-endian words of a request or an answer. */
static u32 control_word(const u8 *p) { return (u32)p[0]|((u32)p[1]<<8)|((u32)p[2]<<16)|((u32)p[3]<<24); }
static void control_put(u8 *p,u32 value) { p[0]=(u8)value; p[1]=(u8)(value>>8); p[2]=(u8)(value>>16); p[3]=(u8)(value>>24); }
#ifndef CONTROL_BARRIER
#if defined(__arm__) || defined(__aarch64__)
#define CONTROL_BARRIER() __asm__ volatile("dmb ish" ::: "memory")
#else
/* The host builds of the contract tests. */
#define CONTROL_BARRIER() __sync_synchronize()
#endif
#endif

/* ARMv7 PoC maintenance is restricted to cache lines owned by one side.
   The mailbox base and every ownership boundary are 64-byte aligned. This
   also accommodates the 32-byte data cache lines on supported Cortex-A cores.
   Linux owns producer/payload; App owns descriptor/consumer. */
#ifndef CONTROL_INVALIDATE
#ifdef __arm__
static void control_invalidate(volatile void *address,u32 length) {
    u32 at=(u32)address,end=at+length;
    __asm__ volatile("dsb sy" ::: "memory");
    for(;at<end;at+=32) __asm__ volatile("mcr p15, 0, %0, c7, c6, 1" :: "r"(at) : "memory");
    __asm__ volatile("dsb sy" ::: "memory");
}
#define CONTROL_INVALIDATE(address,length) control_invalidate(address,length)
#else
#define CONTROL_INVALIDATE(address,length) ((void)(address),(void)(length))
#endif
#endif
#ifndef CONTROL_CLEAN
#ifdef __arm__
static void control_clean(volatile void *address,u32 length) {
    u32 at=(u32)address,end=at+length;
    __asm__ volatile("dsb sy" ::: "memory");
    for(;at<end;at+=32) __asm__ volatile("mcr p15, 0, %0, c7, c10, 1" :: "r"(at) : "memory");
    __asm__ volatile("dsb sy" ::: "memory");
}
#define CONTROL_CLEAN(address,length) control_clean(address,length)
#else
#define CONTROL_CLEAN(address,length) ((void)(address),(void)(length))
#endif
#endif

struct control_mailbox {
    /* Runtime-owned descriptor. ATTACH installs epoch once per buffer.
       state_changes is GRKIT_HOST_STATE_CHANGES plus GRKIT_HOST_RECIPE_CHANGES,
       a copy that Linux can read: the App task cleans this cache line when
       the count changes. */
    u32 magic, version, capacity, epoch[4], state_changes, descriptor_padding[8];
    /* Producer-owned request and release markers. Never wrap request IDs. */
    u32 request, release;
    u32 request_epoch[4], command, length, checksum;
    /* Nonzero while the Linux service runs; the resident loader reads it. */
    u32 service;
    u32 producer_padding[6];
    /* Consumer-owned result. READY publishes all these result fields. */
    u32 claimed, ready, result, response_length, response_checksum, consumer_padding[11];
    u8 payload[GRKIT_CONTROL_PAYLOAD_BYTES];
    /* Consumer-owned bytes, immutable until producer RELEASE. */
    u8 response[GRKIT_CONTROL_PAYLOAD_BYTES];
};
/* Validate the native layout against the generated Rust/Linux ABI. */
_Static_assert(__builtin_offsetof(struct control_mailbox,magic)==GRKIT_CONTROL_MAGIC,"control magic offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,version)==GRKIT_CONTROL_VERSION,"control version offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,capacity)==GRKIT_CONTROL_CAPACITY,"control capacity offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,epoch)==GRKIT_CONTROL_EPOCH,"control epoch offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,state_changes)==GRKIT_CONTROL_STATE_CHANGES,"control state_changes offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,request)==GRKIT_CONTROL_REQUEST,"control request offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,release)==GRKIT_CONTROL_RELEASE,"control release offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,request_epoch)==GRKIT_CONTROL_REQUEST_EPOCH,"control request_epoch offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,command)==GRKIT_CONTROL_COMMAND,"control command offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,length)==GRKIT_CONTROL_LENGTH,"control length offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,checksum)==GRKIT_CONTROL_CHECKSUM,"control checksum offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,service)==GRKIT_CONTROL_SERVICE,"control service offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,claimed)==GRKIT_CONTROL_CLAIMED,"control claimed offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,ready)==GRKIT_CONTROL_READY,"control ready offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,result)==GRKIT_CONTROL_RESULT,"control result offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,payload)==GRKIT_CONTROL_PAYLOAD,"control payload offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,response_length)==GRKIT_CONTROL_RESPONSE_LENGTH,"control response length offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,response_checksum)==GRKIT_CONTROL_RESPONSE_CHECKSUM,"control response checksum offset");
_Static_assert(__builtin_offsetof(struct control_mailbox,response)==GRKIT_CONTROL_RESPONSE,"control response offset");
_Static_assert(sizeof(struct control_mailbox)==GRKIT_CONTROL_SIZE,"control size");
struct control_request {
    u32 sequence, command, length, reserved;
    u8 payload[GRKIT_CONTROL_PAYLOAD_BYTES];
};

_Static_assert(sizeof(struct control_request)==GRKIT_CONTROL_REQUEST_SIZE,"control request size");

static u32 control_checksum(const u8 *bytes,u32 length) {
    u32 crc=~0U, i, bit;
    for(i=0;i<length;++i) {
        crc^=bytes[i];
        for(bit=0;bit<8;++bit) crc=(crc>>1)^(0xedb88320U & (0U-(crc&1U)));
    }
    return ~crc;
}
static void control_init(volatile struct control_mailbox *box,const u32 epoch[4]) {
    volatile u8 *bytes=(volatile u8 *)box;
    u32 i;
    for(i=0;i<sizeof(*box);++i) bytes[i]=0;
    box->version=GRKIT_CONTROL_VERSION_VALUE;
    box->capacity=GRKIT_CONTROL_PAYLOAD_BYTES;
    for(i=0;i<4;++i) box->epoch[i]=epoch[i];
    CONTROL_BARRIER();
    box->magic=GRKIT_CONTROL_MAGIC_VALUE;
}
static u32 control_context(volatile struct control_mailbox *box,const u32 epoch[4]) {
    u32 i;
    if(box->magic!=GRKIT_CONTROL_MAGIC_VALUE) return 0;
    CONTROL_BARRIER();
    if(box->version!=GRKIT_CONTROL_VERSION_VALUE || box->capacity!=GRKIT_CONTROL_PAYLOAD_BYTES) return 0;
    for(i=0;i<4;++i) if(box->epoch[i]!=epoch[i]) return 0;
    return 1;
}
/* Returns the published sequence, or zero without changing the slot. */
static u32 control_submit(volatile struct control_mailbox *box,const u32 epoch[4],
                          u32 command,const u8 *payload,u32 length) {
    u32 sequence, i;
    if(!control_context(box,epoch) || length>GRKIT_CONTROL_PAYLOAD_BYTES || (!payload && length)) return 0;
    sequence=box->request;
    if(sequence!=box->ready || sequence!=box->release || sequence>=GRKIT_CONTROL_SEQUENCE_MAX) return 0;
    CONTROL_BARRIER();
    for(i=0;i<4;++i) box->request_epoch[i]=epoch[i];
    box->command=command;
    box->length=length;
    box->checksum=control_checksum(payload,length);
    for(i=0;i<length;++i) box->payload[i]=payload[i];
    CONTROL_BARRIER();
    box->request=sequence+1;
    return sequence+1;
}
/* Copies a complete candidate into consumer-private RAM. An accepted candidate
   still needs its command and its content checked.
   For a validation error, complete out->sequence with that error. */
static u32 control_acquire(volatile struct control_mailbox *box,const u32 epoch[4],struct control_request *out) {
    u32 sequence, checksum, i, result=GRKIT_CONTROL_ACCEPTED;
    CONTROL_INVALIDATE(&box->request,64);
    if(!control_context(box,epoch)) return GRKIT_CONTROL_EMPTY;
    sequence=box->request;
    if(!sequence || sequence>GRKIT_CONTROL_SEQUENCE_MAX || sequence==box->ready || sequence==box->claimed) return GRKIT_CONTROL_EMPTY;
    CONTROL_BARRIER();
    if(box->ready!=box->release || sequence!=box->ready+1) return GRKIT_CONTROL_EMPTY;
    box->claimed=sequence;
    out->sequence=sequence;
    out->command=box->command;
    out->length=box->length;
    out->reserved=0;
    checksum=box->checksum;
    for(i=0;i<4;++i) if(box->request_epoch[i]!=epoch[i]) result=GRKIT_CONTROL_BAD_CONTEXT;
    if(out->length>GRKIT_CONTROL_PAYLOAD_BYTES) result=GRKIT_CONTROL_BAD_LENGTH;
    if(result==GRKIT_CONTROL_ACCEPTED) {
        CONTROL_INVALIDATE(box->payload,GRKIT_CONTROL_PAYLOAD_BYTES);
        for(i=0;i<out->length;++i) out->payload[i]=box->payload[i];
        if(control_checksum(out->payload,out->length)!=checksum) result=GRKIT_CONTROL_BAD_DIGEST;
    }
    CONTROL_BARRIER();
    if(box->request!=sequence) result=GRKIT_CONTROL_CHANGED;
    return result;
}
/* Publish the result of a claimed request and its response bytes. */
static u32 control_complete(volatile struct control_mailbox *box,u32 sequence,u32 result,const u8 *bytes,u32 length) {
    if(length>GRKIT_CONTROL_PAYLOAD_BYTES || (length && !bytes)) return 0;
    if(!sequence || box->request!=sequence || box->claimed!=sequence || box->ready==sequence) return 0;
    for(u32 i=0;i<length;++i) box->response[i]=bytes[i];
    box->response_length=length;
    box->response_checksum=control_checksum(bytes,length);
    CONTROL_CLEAN(box->response,GRKIT_CONTROL_PAYLOAD_BYTES);
    box->result=result;
    CONTROL_CLEAN(&box->claimed,64);
    CONTROL_BARRIER();
    box->ready=sequence;
    CONTROL_CLEAN(&box->claimed,64);
    return 1;
}
static u32 control_release(volatile struct control_mailbox *box,u32 sequence) {
    if(!sequence || box->ready!=sequence || box->request!=sequence) return 0;
    CONTROL_BARRIER();
    box->release=sequence;
    return 1;
}
/* A command of the includer: answer `request`, whose payload the handler
   may replace with at most GRKIT_CONTROL_PAYLOAD_BYTES response bytes (*length). */
typedef u32 (*control_handler)(void *context,struct control_request *request,u32 *length);
/* Answer one request, if one waits. The first ATTACH installs a nonzero
   nonce. A restarted Linux service reads and reuses this nonce: it must not
   initialize the buffer again. ATTACH and PING change no data; the handler
   answers each other command after an ATTACH. */
static u32 control_poll_once(volatile struct control_mailbox *box,struct control_request *candidate,
                             control_handler handler,void *context) {
    u32 epoch[4], nonce[4], i, any=0, attached=0, result, length=0;
    for(i=0;i<4;++i) { epoch[i]=box->epoch[i]; attached|=epoch[i]; }
    result=control_acquire(box,epoch,candidate);
    if(result==GRKIT_CONTROL_EMPTY) return 0;
    if(result==GRKIT_CONTROL_ACCEPTED) {
        result=0;
        if(candidate->command==GRKIT_CONTROL_ATTACH) {
            if(candidate->length!=16) result=GRKIT_CONTROL_BAD_LENGTH;
            else {
                for(i=0;i<4;++i) {
                    const u8 *p=candidate->payload+4*i;
                    nonce[i]=(u32)p[0]|((u32)p[1]<<8)|((u32)p[2]<<16)|((u32)p[3]<<24);
                    any|=nonce[i];
                    if(attached && nonce[i]!=epoch[i]) result=GRKIT_CONTROL_BAD_CONTEXT;
                }
                if(!any) result=GRKIT_CONTROL_INVALID;
                if(!result) for(i=0;i<4;++i) box->epoch[i]=nonce[i];
            }
        } else if(!attached) result=GRKIT_CONTROL_BAD_CONTEXT;
        else if(candidate->command==GRKIT_CONTROL_PING) {
            if(candidate->length) result=GRKIT_CONTROL_BAD_LENGTH;
        } else if(handler) {
            result=handler(context,candidate,&length);
            if(result || length>GRKIT_CONTROL_PAYLOAD_BYTES) length=0;
        } else result=GRKIT_CONTROL_UNSUPPORTED;
    }
    CONTROL_CLEAN(&box->magic,64);
    return control_complete(box,candidate->sequence,result,candidate->payload,length);
}
#endif
