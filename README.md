Task 4
Make a function called receive_random() that generates random numbers 1-10.

Make a function called measure_luck() that takes the value of i32 as a parameter and returns a string. If the value of the parameter is greater than 3, return a String telling the user that he was unlucky. Otherwise, tell him he was lucky.

In the main function, make a loop, at the beginning of which add 1 to the counter variable. Generate a random number through the function you made.

If the generated value is between 1 and 3, print "Low..."

If the value is between 4 and 6, print "Middle!".

If the value is between 7 and 9, print High!!".

If the value is 10, print "Jackpot!!!" and end the loop.

Otherwise, print "Uncovered".

Add 1 to its counter variable every round.

After the loop, test your luck with the measure_luck() function, using the counter variable as a parameter.


Example run:

Middle!
High!! 
Middle!
Low... 
High!! 
Low...
High!!
High!!
Jackpot!!!
You were UNLUCKY!
