import time

N = 50_000_000

# Тест 1: сумма арифметической прогрессии (аналог Rust-теста)
start = time.perf_counter()
total = 0
for i in range(N):
    total += i
t1 = time.perf_counter() - start

# Тест 2: решето Эратосфена (аналог Rust-теста)
LIMIT = 5_000_000
start = time.perf_counter()
sieve = bytearray([1]) * (LIMIT + 1)
sieve[0] = 0
if LIMIT >= 1:
    sieve[1] = 0
i = 2
while i * i <= LIMIT:
    if sieve[i]:
        sieve[i*i::i] = bytearray(len(sieve[i*i::i]))
    i += 1
primes_count = sum(sieve)
t2 = time.perf_counter() - start

# Тест 3: сортировка 10 млн чисел (аналог Rust-теста)
import random
start = time.perf_counter()
data = list(range(10_000_000))
random.shuffle(data)
data.sort()
t3 = time.perf_counter() - start

print(f"Тест 1 (сумма {N} итераций): {t1*1000:.3f} мс")
print(f"Тест 2 (решето до {LIMIT}): {t2*1000:.1f} мс, найдено {primes_count} простых")
print(f"Тест 3 (сортировка 10 млн): {t3*1000:.1f} мс")