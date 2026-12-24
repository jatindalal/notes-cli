#include "notes.h"
#include <sqlite3.h>

sqlite3 *open_notes(const char *db_path)
{
	sqlite3 *db_handle;
	if (sqlite3_open_v2(db_path, &db_handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, NULL)
		== SQLITE_OK) {
		return db_handle;
	}
	return NULL;
}

bool close_notes(sqlite3 *db_handle)
{
	if (sqlite3_close_v2(db_handle) == SQLITE_OK) {
		return true;
	}
	return false;
}

int _query_callback(void *data,
	int num_cols,
	char **col_values,
	char **col_names)
{
	if (data != NULL) {
		notes_t *result = (notes_t *)data;

		// create the note_t
		note_t *n = (note_t *)malloc(sizeof(note_t));
        n->id = -1;
        n->text = NULL;
        n->day = NULL;
        n->title = NULL;
		for (int i = 0; i < num_cols; ++i) {
			// indexing using a signed integer is bad
			if (strcmp(col_names[i], "id") == 0) {
				// assumes that there's no error while conversion
				n->id = strtol(col_values[i], NULL, 10);
			} else if (strcmp(col_names[i], "title") == 0) { // text values can be null
                n->title = (char *)malloc(sizeof(char) * (strlen(col_values[i]) + 1));
				strcpy(n->title, col_values[i]);
			} else if (strcmp(col_names[i], "text") == 0 && col_values[i] != NULL) { // text values can be null
                n->text = (char *)malloc(sizeof(char) * (strlen(col_values[i]) + 1));
				strcpy(n->text, col_values[i]);
			} else if (strcmp(col_names[i], "day") == 0) {
                n->day = (char *)malloc(sizeof(char) * (strlen(col_values[i]) + 1));
				strcpy(n->day, col_values[i]);
			}
		}

		// append it to the list of notes_t
		if (result->container == NULL) {
			result->container = (note_t **)malloc(sizeof(note_t *));
			result->capacity = 1;
		} else if (result->size == result->capacity) {
			note_t **new_notes = (note_t **)realloc(result->container, result->capacity * 2 * sizeof(note_t *));
            if (new_notes == NULL) {
                // i have no idea what to do here other than return
                return 1;
            }
            result->container = new_notes;
            result->capacity *= 2;
		}
        result->container[result->size] = n;
        result->size++;
	}
	return 0;
}

bool validate_schema(sqlite3 *db_handle)
{
	return sqlite3_exec(db_handle, SCHEMA_QUERY,
			   _query_callback, NULL, NULL)
		== SQLITE_OK;
}

bool add_note(sqlite3 *db_handle, const char *note_title, const char *note_text)
{
	sqlite3_stmt *stmt = NULL;
	if (sqlite3_prepare_v2(db_handle, "INSERT INTO note (title, text) VALUES(?, ?)", -1, &stmt, NULL) != SQLITE_OK) {
		sqlite3_finalize(stmt);
		return false;
	}
	if (sqlite3_bind_text(stmt, 1, note_title, -1, SQLITE_STATIC) != SQLITE_OK) {
		sqlite3_finalize(stmt);
		return false;
	}
	if (sqlite3_bind_text(stmt, 2, note_text, -1, SQLITE_STATIC) != SQLITE_OK) {
		sqlite3_finalize(stmt);
		return false;
	}
	if (sqlite3_step(stmt) != SQLITE_DONE) {
		sqlite3_finalize(stmt);
		return false;
	}
	return sqlite3_finalize(stmt) == SQLITE_OK;
}

bool delete_note(sqlite3 *db_handle, int note_id)
{
	// TODO: length provided in snprintf is not optimal
	// TODO: delete silently fails if note_id is not present
	const char *delete_query_format_str = "DELETE FROM note where id = \"%d\"";
	char query_buffer[40];
	snprintf(query_buffer, 40, delete_query_format_str, note_id);
	return sqlite3_exec(db_handle, query_buffer, _query_callback, NULL, NULL)
		== SQLITE_OK;
}


void free_note(note_t **n)
{
    free((*n)->text);
    free((*n)->title);
    free((*n)->day);
    free((*n));
    *n = NULL;
}

void free_notes(notes_t **notes_address)
{
    notes_t *result = *notes_address;
    for (int i = 0; i < result->size; ++i) {
        free_note(&(result->container[i]));
    }
    free((*notes_address)->container);
    free(*notes_address);
    *notes_address = NULL;
}

notes_t *list_notes(sqlite3 *db_handle)
{
	const char *list_query = "SELECT id, title, text, day FROM note;";
	notes_t *result = (notes_t *)malloc(sizeof(notes_t));
	result->size = 0;
    result->capacity = 0;
	result->container = NULL;

	if (sqlite3_exec(db_handle, list_query, _query_callback, result, NULL) != SQLITE_OK) {
		free_notes(&result);
	}
	return result;
}
