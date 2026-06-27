#ifndef CLOOM_ENGINE_H
#define CLOOM_ENGINE_H

#include <stdint.h>

extern int32_t loom_init(const char *path);
extern int32_t loom_open(const char *path);
extern char *loom_create_page(const char *title, const char *page_type, const char *parent_id);
extern char *loom_get_page(const char *id);
extern int32_t loom_update_page_content(const char *id, const char *content);
extern char *loom_search(const char *query, const char *path);
extern void loom_free_string(char *s);
extern void loom_close(void);

#endif
