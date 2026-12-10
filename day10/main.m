#import <Foundation/Foundation.h>
#import "HSAIPathFinding.h"

typedef NS_ENUM(char, TerrainType) {
    path    = '.',
    crystal = '#',
    robot   = '@',
    shelter = 'S',
    };


@interface Region : NSObject
@property (nonatomic, retain) NSMutableArray<NSNumber* > *tiles;
@property (nonatomic) CGSize size;
- (void)            dump;
- (BOOL)       parseLine: (NSString*) line;
- (instancetype)    init;
- (unichar)     valueAtx: (int) x y: (int) y;
- (NSUInteger)     solve;
- (NSUInteger)solvePart2;
@end

@interface RobotPathFinder : NSObject <HSAIPathFindingDelegate>
- (NSArray<HSAIPathFindingNode* >*) findPathFrom: (CGPoint) start to: (CGPoint) end;
@property (nonatomic, retain) Region* region;
@end


@implementation Region
- (instancetype)    init {
  self = [super init];
  if (self) {
    self.size = CGSizeMake(0, 0);
    self.tiles = [NSMutableArray new];
  }
  return self;
}
- (BOOL)       parseLine: (NSString*) line {
  CGSize s = self.size; // This is copy.
  if (s.width == 0) {
    s.width = [line length];
  }
  s.height ++;
  self.size = s; // overwrite the value with modified copy

  // Iterate on charaters (here we could do some thing simple since
  // the text is ASCII only)
  // Source - https://stackoverflow.com/a/23397279
  // Posted by Daniel Bruce, modified by community. See post 'Timeline' for change history
  // Retrieved 2026-12-10, License - CC BY-SA 3.0

  NSUInteger len = [line length];
  unichar buffer[len+1];

  [line getCharacters:buffer range:NSMakeRange(0, len)];

  // NSLog(@"getCharacters:range: with unichar buffer");
  unichar j = 'A';
  unichar k = 'a';
  for(int i = 0; i < len; i++) {
    unichar c = buffer[i];
    if (c == robot) {
      c = j++;
    } else if (c == shelter) {
      c = k++;
    }
    [self.tiles addObject: [NSNumber numberWithShort:c]];
  }
  return true;
}

- (void)            dump {
  NSMutableString* buffer = [NSMutableString new];
  NSLog(@"Will dump %lu elements", self.tiles.count);
  int i= 0;
  for (NSNumber* tt in self.tiles) {
    if (i == self.size.width) {
      NSLog(@"%@", buffer);
      [buffer setString:@""];
      i = 0;
    }
    i++;
    [buffer appendFormat:@"%C", [tt shortValue]];
  }
  NSLog(@"%@", buffer);
}

- (NSMutableArray<NSValue* >*) getElement: (char) elementType {
  NSMutableArray<NSValue* >* elements = [NSMutableArray new];
  int i= 0;
  int w = self.size.width;
  char start = 'A';
  char end   = 'Z';
  if (elementType == 'S') {
    start = 'a';
    end   = 'z';
  }
  for (NSNumber* tt in self.tiles) {
    if (start <= [tt shortValue] && [tt shortValue] <= end) {
      int x = i % w;
      int y = i / w;
      [elements addObject:
                [NSValue valueWithPoint:CGPointMake(x, y)]];
    }
    i++;
  }
  return elements;
}

- (NSArray<NSValue* >*) getRobots {
  return [self getElement:'@'];
}

- (NSMutableArray<NSValue* >*) getShelters {
  return [self getElement:'S'];
}

- (unichar)     valueAtx: (int) x y: (int) y {
  int idx = y * self.size.width + x;
  return [self.tiles[idx] shortValue];
}


- (NSUInteger)      solve {
  // NSLog(@"------ SOLVING -----");
  NSUInteger acc = 0;
  NSArray<NSValue* >* robots = [self getRobots];
  NSMutableArray<NSValue* >* shelters = [self getShelters];
  RobotPathFinder* finder = [RobotPathFinder new];
  finder.region = self;
  // A -> a
  // B -> b
  for (NSValue* robotPos in robots) {
    int i = -1;
    for (NSValue* shelterPos in shelters) {
      NSArray<HSAIPathFindingNode* >* path =
      [finder findPathFrom:
                [robotPos pointValue] to:
                [shelterPos pointValue]];
      if (path.count > 0) {
        // NSLog(@"found path in %lu steps from %C to %C",
        //       path.count,
        //       [self valueAtx: [robotPos pointValue].x y:[robotPos pointValue].y],
        //       [self valueAtx: path[path.count-1].point.x y:path[path.count-1].point.y]
        //      );
        acc += path.count;
        break;
      }
      i++;
    }
    if (i > -1) {
      // NSLog(@"Remove Shelter[%d]", i);
      [shelters removeObjectAtIndex: i];
    }
  }
  return acc;
}

/**
 * This will be tougth...
 * My guess is that the number of solutions is gigantic, and the
 * best bet is to precompute for all cells the number of steps
 * to take.
 */
- (NSUInteger)      solvePart2 {
  return 0;
}

@end


@implementation RobotPathFinder
- (NSArray<HSAIPathFindingNode* >*) findPathFrom: (CGPoint) start to: (CGPoint) end
{
  HSAIPathFinding *pathFinder = [[HSAIPathFinding alloc] init];
  pathFinder.delegate = self;
  pathFinder.heuristic = [HSAIPathFindingHeuristic manhattanHeuristic];

  // returns an array of HSAIPathFindingNodes
  return [pathFinder findPathFrom: start to: end];
}

- (BOOL) nodeIsPassable: (HSAIPathFindingNode *) node
{
  // The logic you use to figure out if a node is passable.
  CGPoint here = node.point;
  return [self.region valueAtx: here.x y: here.y] != crystal;
}

- (NSArray *) neighborsFor: (HSAIPathFindingNode *) node
{
  // The logic you use to figure out neighbors
  CGPoint here = node.point;
  NSMutableArray<HSAIPathFindingNode* >* neighbors = [NSMutableArray new];
  CGPoint left  = CGPointMake(here.x - 1, here.y);
  CGPoint top   = CGPointMake(here.x, here.y - 1);
  CGPoint right = CGPointMake(here.x + 1, here.y);
  CGPoint bottom= CGPointMake(here.x, here.y + 1);

  if ([self.region valueAtx: left.x y: left.y] != crystal) {
    HSAIPathFindingNode* leftNode = [[HSAIPathFindingNode alloc]
                                      initWithPosition: left];
    [neighbors addObject: leftNode];
  }
  if ([self.region valueAtx: top.x y: top.y] != crystal) {
    HSAIPathFindingNode* topNode = [[HSAIPathFindingNode alloc]
                                     initWithPosition: top];
    [neighbors addObject: topNode];
  }
  if ([self.region valueAtx: right.x y: right.y] != crystal) {
    HSAIPathFindingNode* rightNode = [[HSAIPathFindingNode alloc]
                                       initWithPosition: right];
    [neighbors addObject: rightNode];
  }
  if ([self.region valueAtx: bottom.x y: bottom.y] != crystal) {
    HSAIPathFindingNode* bottomNode = [[HSAIPathFindingNode alloc]
                                        initWithPosition: bottom];
    [neighbors addObject: bottomNode];
  }
  if (neighbors.count == 0) {
    NSLog(@"[WARNING] It's a dead end here %f, %f", here.x, here.y);
  }
  return neighbors;
}
@end



@interface Puzzle : NSObject
+ (Puzzle*)    parse: (NSString*) input;

@property (nonatomic, retain) NSMutableArray<Region* > *regions;

@end


@implementation Puzzle
+ (Puzzle*)    parse: (NSString*) input {
  // Split lines by \n
  NSArray<NSString *> *lines =
    [input componentsSeparatedByCharactersInSet:
             [NSCharacterSet newlineCharacterSet]];

  Puzzle* puzzle = [Puzzle new];
  puzzle.regions = [NSMutableArray new];
  NSLog(@"Puzzle has %lu lines", lines.count);
  Region* current = [Region new];
  for (NSString* line in lines) {
    if ([line isEqual:@""]) {
      // Current region is over
      [puzzle.regions addObject: current];
      current = [Region new];
    }
    [current parseLine: line];
  }
  return puzzle;
}
@end


int main(int argc, char** argv) {
  NSMutableArray<NSString* >* nsArgs = [NSMutableArray new];
  for (int i=0; i<argc; ++i) {
    [nsArgs addObject: [NSString stringWithUTF8String: argv[i]]];
  }

  if ([nsArgs count] < 2) {
    NSLog(@"Usage: %@ <puzzle.txt>", nsArgs[0]);
    return 1;
  }
  // Check arguments
  // for (NSString *arg in nsArgs) {
  //   NSLog(@"%@", arg);
  // }
  NSError * error;
  NSString* input = [NSString
                      stringWithContentsOfFile:nsArgs[1]
                                      encoding:NSUTF8StringEncoding
                                         error:&error];
  if (!input) {
    NSLog(@"Failed to read %@: %@", nsArgs[1], error.localizedDescription);
  }

  Puzzle* puzzle = [Puzzle parse: input];
  // NSLog(@"Dump region 0 of %lu regions:", puzzle.regions.count);
  // [puzzle.regions[0] dump];
  NSUInteger acc = 1;
  for (Region* region in puzzle.regions) {
    acc *= [region solve];
  }
  NSLog(@"Result: %lu", acc);

  return 0;
}
