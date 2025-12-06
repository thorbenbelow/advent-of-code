package main

import (
	"fmt"
	"log"
	"math"
	"os"
	"strconv"
	"strings"
)

func main() {

	input, err := os.ReadFile("input.txt")
	if err != nil {
		log.Fatal(err)
	}

	s1, err := part1(string(input))
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(s1)

	s2, err := part2(string(input))
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(s2)
}

func part1(input string) (int, error) {

	res := 0

	ranges := strings.Split(input[:len(input)-1], ",")
	for _, r := range ranges {
		bounds := strings.Split(r, "-")

		// number of digits in lower bound
		ll := len(bounds[0])

		l, err := strconv.Atoi(bounds[0])
		if err != nil {
			return 0, err
		}

		r, err := strconv.Atoi(bounds[1])
		if err != nil {
			return 0, err
		}

		// iterate over the range
		for i := l; i <= r; i++ {
			if i >= int(math.Pow10(ll)) {
				ll++
			}

			if ll%2 != 0 {
				continue
			}

			it := int(math.Pow10(ll / 2))

			a := i / it
			if a == 0 {
				continue
			}

			b := i % (a * it)

			if a == b {
				res += i
			}
		}
	}

	return res, nil
}

func part2(input string) (int, error) {
	res := 0

	ranges := strings.SplitSeq(input[:len(input)-1], ",")
	for rangePair := range ranges {
		bounds := strings.Split(rangePair, "-")

		l, err := strconv.Atoi(bounds[0])
		if err != nil {
			return 0, err
		}

		r, err := strconv.Atoi(bounds[1])
		if err != nil {
			return 0, err
		}

		for i := l; i <= r; i++ {
			s := strconv.Itoa(i)

			for j := 1; j <= len(s)/2; j++ {
				if len(s)%j != 0 {
					continue
				}

				pattern := s[:j]
				count := len(s) / j

				if strings.Repeat(pattern, count) == s {
					res += i
					break
				}
			}

		}
	}

	return res, nil
}
