import time


def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


def main():
    n = 32
    start = time.time()
    result = fib(n)
    end = time.time()
    print(f"fib({n}) = {result}")
    print(f"Time taken: {end - start:.6f} seconds")


if __name__ == "__main__":
    main()
