#ifndef NOTES_H
#define NOTES_H

#include <errno.h>
#include <sqlite3.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>

static const char *SCHEMA_QUERY = "                         \
CREATE TABLE IF NOT EXISTS \"note\" (                       \
	\"id\" INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,      \
	\"title\" VARCHAR NOT NULL,                             \
	\"text\" VARCHAR,                                       \
	\"day\" TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL    \
);";


typedef struct {
    int id;
    char *title;
    char *text;
    char *day;
} note_t;

typedef struct {
    note_t **container;
    size_t size;
    size_t capacity;
} notes_t;

void free_note(note_t **n);
void free_notes(notes_t **n);

int _query_callback(void *data, int num_cols, char **col_values, char **col_names);

sqlite3 *open_notes(const char *db_path);
bool close_notes(sqlite3 *db_handle);
bool validate_schema(sqlite3 *db_handle);
bool add_note(sqlite3 *db_handle, const char *note_title, const char *note_text);
bool delete_note(sqlite3 *db_handle, int note_id);
notes_t *list_notes(sqlite3 *db_handle);


#endif // NOTES_H
