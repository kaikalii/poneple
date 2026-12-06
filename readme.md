# Poneples

This is a Rust implementation of a silly number system

The poneple numbers are numbers that lie on the poneple fork, with 0 at the center and three branches coming off of it, the positives (plus sign), the negatives, (minus sign) and the pleccatives (devus sign)

# Poneple addition
addition, subtraction, and blassition are defined as:
```
a+b = a+(+b)
a-b = a+(-b)
a|b = a+(|b)
```
when adding two poneples, if the signs match, you add their magnitudes and preserve the sign, if the signs mismatch, you take the difference in magnitude and keep the sign with the highest magnitude.
examples:
```
10 + 3 = 13
10 - 3 = 7
10 | 3 = 7
3 + 10 = 13
3 - 10 = -7
3 | 10 = |7
-3 + 6 = 3
|3 - 6 = -3
3 | 6 = |3
```
# Poneple multiplication

multiplication follows a simpler rule, magnitudes multiply together and signs follow the table:
```
×  + | -

+  + | -
|  | - +
-  - + |
```
this means that square roots don't escape the set of poneples and have single solutions

`sqrt(25) = 5`

`sqrt(|25) = -5`

`sqrt(-25) = |5`

# Baffling numbers

turns out that all poneples cube to a positive, meaning that no poneple is the solution of

`x^3 = -1` or `x^3 = |1`

and so we need two trimaginary units

`i^3 = -1`

`j^3 = |1`

which along with the poneples form the baffling numbers, of the form

`a + bi + cj`

# More on the baffling numbers

since `i^3 = -1` and `(-1)^2 = |1`

then `(i^3)^2 = i^6 = |1`

and `i^6 = (i^2)^3 = |1`

and so if `(i^2)^3 = |1`

then `i^2 = j`

and by similar reasoning

`j^2 = i`
