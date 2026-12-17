// Slimmark's engine, as the Mac and Windows apps see it. Every call takes and returns JSON text
// (UTF-8). Free every returned string with slimmark_free. Safe to call from many threads.
#ifndef SLIMMARK_H
#define SLIMMARK_H

#ifdef __cplusplus
extern "C" {
#endif

// {"version":"0.1.0","reads":[...],"writes":[...]}
char *slimmark_version(void);

// Request {"source":"/in.jpg","output":"/out.jpg","settings":{...},"score":true}
// Response {"ok":true,"format":"jpeg","outputBytes":123,...} or {"ok":false,"error":"code","detail":"..."}
char *slimmark_compress(const char *request_json);

// A file path in; {"ok":true,"format":"png","width":1,"height":1,"bytes":1,"needsSystemDecoder":false} out.
char *slimmark_probe(const char *path);

// Request {"output":"/out.zip","entries":[{"path":"/a.jpg","name":"folder/a.jpg"}]}
char *slimmark_zip(const char *request_json);

void slimmark_free(char *s);

#ifdef __cplusplus
}
#endif

#endif
