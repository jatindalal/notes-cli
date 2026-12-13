#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <getopt.h>
#include <string.h>

#include "query.h"
#include "notes.h"

static void usage(const char *program)
{
    fprintf(stderr, "usage: %s [-i db-path] [-l] [-d note-id] [-a text]\n", program);
}

int main(int argc, char **argv)
{
    const char *db_path = "./db.sqlite";
    const char *add_text = NULL;
    int list = 0;
    long long note_id = -1;
    char *end_ptr;
    static struct option options[] = {
        { "db", required_argument, NULL, 'i'},
        { "list", no_argument, NULL, 'l'},
        { "add", required_argument, NULL, 'a'},
        { "delete", required_argument, NULL, 'd'},
        { "help", no_argument, NULL, 'h'},
        { NULL, 0, NULL, 0}
    };
    int option;
    while ((option = getopt_long(argc, argv, "i:la:d:h", options, NULL)) != -1) {
        switch (option) {
            case 'i':
                db_path = optarg;
                break;
            case 'l':
                list = 1;
                break;
            case 'a':
                add_text = optarg;
                break;
            case 'd':
                note_id = strtoll(optarg, &end_ptr, 10);
                if (*end_ptr != '\0') {
                    fprintf(stderr, "Invalid delete item id: \"%s\"\n", optarg);
                    return 1;
                }
                break;
            case 'h':
                usage(argv[0]);
                return 0;
            default:
                usage(argv[0]);
                return 1;
        }
    }

    sqlite3 *db_handle = open_notes(db_path);
    if (db_handle == NULL) {
        perror("Couldn't open database!\n");
        return 1;
    }
    if (!validate_schema(db_handle)) {
        perror("Couldn't create database schema, failure on validation!");
        return 1;
    }

    if (add_text != NULL) {
        add_note(db_handle, add_text);
    }
    if (note_id != -1) {
        delete_note(db_handle, note_id);
    }
    if (list != 0) {
        query_result *result = list_notes(db_handle);
        for (int i = 0; i < result->num_rows; ++i) {
            for (int j = 0; j < result->rows[i]->num_cols; ++j) {
                printf("%s: %s, ",
                    result->rows[i]->col_names[j],
                    result->rows[i]->col_values[j]);
            }
            printf("\n");
        }
        free_result(result);
    }
    return 0;
}
