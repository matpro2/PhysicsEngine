// Maximum flow in a small network (Edmonds-Karp: repeatedly push flow along
// the shortest path that still has free capacity). capacity[a][b] is the
// capacity of the edge a -> b. The networks used here have about 15 nodes.

export function maxFlow(capacity: number[][], source: number, sink: number): number {
  const size = capacity.length
  const residual = capacity.map((row) => [...row]) // free capacity left on each edge
  let total = 0

  for (;;) {
    // Breadth-first search for a path from source to sink.
    const previous: number[] = new Array(size).fill(-1)
    previous[source] = source
    const queue = [source]
    while (queue.length > 0 && previous[sink] === -1) {
      const node = queue.shift()!
      for (let next = 0; next < size; next++) {
        if (previous[next] === -1 && residual[node][next] > 0) {
          previous[next] = node
          queue.push(next)
        }
      }
    }
    if (previous[sink] === -1) {
      return total // no path left: the flow is maximal
    }

    // The path can carry as much as its smallest free capacity.
    let pushed = Infinity
    for (let node = sink; node !== source; node = previous[node]) {
      pushed = Math.min(pushed, residual[previous[node]][node])
    }
    for (let node = sink; node !== source; node = previous[node]) {
      residual[previous[node]][node] -= pushed
      residual[node][previous[node]] += pushed
    }
    total += pushed
  }
}
