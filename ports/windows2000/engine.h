#ifndef IAGO_ENGINE_H
#define IAGO_ENGINE_H
typedef struct { int cell[64]; int turn; } Board;
void init(Board *b);
int flips(const Board *b,int p,int side,int apply,Board *out);
int play(Board *b,int p);
int available(const Board *b,int side);
int choose(const Board *b,int depth);
int count(const Board *b,int side);
#endif
