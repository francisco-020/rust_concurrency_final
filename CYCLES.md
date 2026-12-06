Cycles - Final Exam

12/3/2026

Step 0: Perplexity 
After forking the repo from the given link and cloning it onto my laptop I first wanted to see what the given task from the client was and what was wrong with the given program that the junior dev implemented. I made sure to read the README file and the CLIENT.md file as well. After going over those files and seeing the README complaints I started off by running the test file. The test file gave me 18 total tests, 11 passed, 6 failed, and 1 ignored. It took me a while to fully understand to fully interpret and understand the results but eventually the first thing I noticed was that jobs with a cost of 60 were still being dispatched consecuvitely even though the total available budget is only 100. The budgest also remains at 0 but im not sure yet what that means exactly. Another clear issue was that one of the tests expected three jobs to complete, but only one completed it stopped prematurely. The timestamps also show that the jobs execute one after another instead of concurrently because we have several workers. After going through the tests I need to better understand why the fails are happening. I need to see why the budget remains at zero, why the manager can dispatch jobs that exceed the available budget, why the program stops prematurely, why are the 8 workers not being used at the same time. And additionally I also have to see if first come first served is truly the most efficient outcome. Ill probably need to run some benchmark against different scheduling approaches for this. 

Step 1 Comprehension: 
So far my current understanding of the main requirements of the program is that it should optimally handle scheduling jobs while working with a limited amount of workers and a limited budget. The client provides 1000 jobs, 8 workers, 100 budget units, IO jobs that each cost 10 units, CPU jobs that cost 35 units each and an average duration of 200ms and average interval of 20ms these are the givens. I also learned that the budget does not represent CPU usage, both IO and CPU jobs perform CPU-bound they just have different costs for scheduling. We also need to be aware that in this problem budget is really important because it directly determines how many more jobs we can dispatch meaning the amount of workers available doesnt contribute much to it. We can have several workers open but most of our budget can be used up by two CPU jobs. I can also see that the program is divided into producer, dispatch, policy, manager, workers, and monitor. The producer sends jobs over time, the dispatch policy stores the waiting jobs and determines which jobs go next, the manager checks available resources, reservers them and sends jobs to the workers the workers then execute the jobs and the monitor records the activity of the system. Also because the job can be assigned to a worker without having started executing the budget must be reserved at dispatch rather than execution this is what probably caused one of the failed test earlier because the manager could think more resources are available than there actually are. Looking through the solution.rs I was able to decide which areas Id want to start analyzing and working on initially. The scheduling policy is probably my first one. The current implementation uses a VecDeque and follows a first come first serve approach. An initial thought off the top of my head is to select jobs based on what fits within the current budget instead of strictly following arrival order but that introduced me to a new issue which can leave more expensive jobs waiting for a really long time is IO jobs keep coming in. I will need to keep brainstorming as I go for better approaches. Budget reservation is another section I want to tackle I noticed that the worker slot is reserved during dispatch but the budget is not reserved until the job starts which contradicts the client documentation and appears to explain some of the failed test too. Should_stop also allows the manager to stop if all currently arrived jobs have been completed even if the producer has not finished submitting jobs which helped me understand why an empty queue does not mean that the program is done. I realize we will have to implement a lot of previously worked tools from rust that we have used in class like mutexes Arc Condvar this is something I will likely find challenging since they're still fairly new concepts that a struggled with in class. 

Step 2: Engagement 

Cycle 1 - Budget Reservation 

Attempt:
I started with the budget reservation issue since it was an obvious problem and seemed easier to start with. For on_dispatch and on_start I decided that budget should be reserved on_dispatch alongside the worker reservation rather than waiting for the worker to actually start the job. My expectation was that this would resolve some of the failed tests that relate to the budget without necessarily fixing other issues. 

Consultation: 
I started investigation possible implementations with AI and online resources. A key thing was that I had to make sure was that I removed the reservation from on_start as well so that the same job would not be counted twice. I also learned that the underscore in _t was an intentional unused variable. Since I needed the task parameter in on_dispatch I changed it to t and did the opposite in on_start. The engine already releases the budget when a job finishes so I did not need to modify that section 

Implementation: 
I moved the cpu_reserved increment and the peak_cpu check into on_dispatch and left on_start responsible for incrementing the started counter.
I ran the cargo test again and the results were 15 passed, 2 failed, 1 ignored compared to the previous test before any changes which consisted of 11 passed and 6 failed. The bad_policy, budget_wait, wake and cpu_budget_limits_expensive_tasks test are now passing. Some new errors did arise though like the procedure_follows_a_scheduled_arrival_time test was previously passing but now fails Id have to investigate further to identify the root cause. The budget is also properly reflected in the terminal when a job is dispatched. For now the change has resolved the budget reservation problem 

Cycle 2: - Premature Shutdown 

Attempt: 
For the second cycle I focused on fixing the premature shutdown problem. I addressed the should_stop function I noticed that the condition e && (z || d) allows the manager to stop even if the producer has not finished submitting jobs.My initial thought was to remove d from the condition altogether and only keep e && z since those are the two conditions the client actually needs.


Consulation: 
I learned that even though we no longer need the Counters parameters we should keep it because the function is alled from engine.rs which we are not supposed to modify, instead we can renamte it to _c.

Implementation: 
I removed the declaration of d and simplified the return condition to e&&z. After applying these changes I ran the test again and the results were great. Results showed that 17 passed 0 failed and 1 ignored. Meaning both of the previously failed test are no passing as well. All the tests are passing now but the program still has several short comings which shows that the current tests are not sufficient to properly test the full scope of what the client needs. For example we still need to address the issue of workers executing jobs sequentially. I will likely have to implement new tests to properly ensure all requirements are being met 

Cycle 3 - Worker Concurrency 

Attempt: 
We know that all 17 active tests are passing but I still see several issues with the program. One of them being jobs executing sequentially despite having eight workers. My plan is to submit eight IO jobs simultaneously and examine whether their execution times overlap. Each job costs 10 budget units meaning all eight jobs should fit within our constraints of 8/8 workers required and 80/100 budget 

Consulation 

I was thinking I can test whether the program finishes within a certain number of milliseconds, but that would not be reliable because different computers have different performance capabilities. Knowing that I think checking the actual start and finish timestamps of each job is the way to go. If one job starts before another finishes, their executions times overlap. This provides stronger evidence of concurrent execution without relying on an arbitrary performance threshold. 

Implementation: 

I added a new test called workers_execute_jobs_concurrently to test.rs I used nested loops to compare the start and finish times of every unique pair of jobs and check if their execution times overlap. After running the tests I got the following results: 17 passed 1 failed and 1 ignored. The new implemented test was the only one that failed which is what I was already expecting. This shows that worker 7 executed all eight jobs by itself. The first job started at 16ms and the last job finished at 176ms, even though all eight worker slots and 80 budget units were reserved only one worker was actually executing jobs. This also confirmed that the original tests were not sufficient to verify all of the clients requirements.

Attempt: 

Now that I confirmed my initial thoughts of the problem by creating the new tests I went back to the solution.rs file to attempt and solve the run_worker issues. I believe the issue is that mutex is preventing the other workers from receiving jobs while one worker is executing a job. 

Consultation:  

I learned that because the receiver is locked inside the while let condition, the mutex guard remains alive throughout the whole loop body. This means that the mutex is still locked even while the job is executing. Removing the mutex entirely will introduce other problems since the workers shre the same received I instead just want to limit the scope of the mutex so that it is released immediatley after receiving a job. This should allow the other workers to receive their own jobs while the first worker is still executing. 


Implementation:  

What I ended up doing was replacing the while let with a regular loop and creating a separate scope where the worker receives the job this way the mutex gets released once the job is received instead of holding onto it throughout the entire execution of the job. Everything else in the function stayed the same. I ran my individual test again and this time it passed going through the terminal output I could actually see all 8 workers being used and jobs were starting before other jobs had finished. Previously worker 7 was doing all the work and the last job finished at 176ms compared to now where the last job finished at 49ms which is roughly a 72% improvement in completion time. Of course this is only one run and Id probably need to run more tests to get a more accurate comparison. I then ran all the tests again and got 18 passed, 0 failed and 1 ignored with an execution time of 0.33 seconds so nothing from my previous changes appears to have been affected. This proved why additional tests were needed since all the original tests were passing despite the program still having issues. I also didnt realize how much the scope of a mutex could affect performance until I tested it myself.


Cycle 4 - Improving the Scheduling Policy 

Attempt: 

In this cycle I focused on improving the scheduling, before anything I ran the benchmark provided by the client to see how my current solutions performs against the baseline. Since both are still using FCFS I expected the results to be fairly similar. 

Baseline: 39.129s
Solution: 39.039s
Time saved: 0.23%

The output showed that several instances where there were available workers and some available budget but the manager was still waiting because the next job in the queue was too expensive. This ties back directly to my initial idea from step 1 of selecting jobs based on what fits in the available budget instead of strictly following arrival order

Consultation: 

I learned that this is essentially a First Fit approach where instead of only checking the first job we iterate through the queue until we find one that fits. One downside is that we now have a worst case time complexity of O(n) instead of O(1) when selecting a job. Another concern that was raised is that expensvie jobs potentially being left behind.

Implementation: 

I changed the pop function to iterate through the queue and return the first job that fits within the available resources. I kept the same VecDeque and didnt change anything else. All active tetst passed so I proceeded to run the benchmark again. Results were: 

Baseline: 40.087s
Solution: 39.001s
Time saved: 2.71%

The improvement was not as big as I was expeting but I still managed to save a little over a second. Towards the end of the output I noticed that most of the remaining jobs being dispateched were CPU jobs. There were several instances where 6 workers were available and 30 budget units were still available but not other job could fit it. This might be because allowing cheaper jobs to get ahead we are leaving too many expensive jobs towards the end of the workload and hurting overall performance. Ill have to try to experiment with another approach that takes this into consideration if see if that yields better results.


Cycle 5 - Best Fit Scheduling 

Attempt: 

With this approach I wanted to try and see what would happend if I prioritized the more expensive jobs indtead. I wanted to do this because what if I could get more CPU jobs out of the way earlier so that I could avoid a bunch of them left towards the end where only two workers can be used at a time. 

Consultation: 

I decided to try a Best Fit approach where instead of returning the first job that fits I go through the queue and select the most expensive job that fits within the available budget. I can still dispatch IO josb when CPU jobs dont fit. One concern with this approach is that I could now be delaying IO jobs instead but I wanted to see what the results would look like


Implementation: 

I modified the pop functoin again and added a variable called best which keeps track of the index of the most expensive job that fits. If another job with a higher cost is found I just update the best once I finish going through the queue I removed and return that job. 

Benchmark results: 40.376s
Solution: 37.375s
Time saved: 7.43%

The improvement was bigger than the previous attempt. Going through the output I also noticed that at the end of the workload most of the remaining jobs were IO jobs and all 8 workers were being used at several points instead of just two like in the previous improvement. Im also wondering if taking the duration of the time into consideration could improve the scheduling further since task 995 had a duration of 1459ms and was the last job to finish. But I think I'll stick with this approach since it gave me a decent improvement. A limitation of my benchmark is that each comparison generates a different workload. The baseline and solution run the same jobs within each comparison but I still cant guarantee that the Best Fit will always outperform First Fit. 


Step 3: Discourse

Manauri Rodriguez

His approach: 

He fixed the budget reservation, worker concurrency and premature shutdown issues similarly to me. He implemented First Fit and then experimented with an aging system to prevent jobs from waiting too long. His benchmark results were worse with aging so he decided to revert back to First Fit.

Feedback I gave him: 

I found his aging approach interesting since I also noticed that CPU jobs were being disadvantaged with First Fit. I would suggest trying to prioritize the most expensive job that fits since I got better results with that approach. I also think running more benchmarks would help since the workloads are randomly generated.

Feedback on my approach: 

Manauri mentioned how prioritizing CPU jobs could introduce the opposite problem I had with First Fit. where now the IO jobs are being left behind. Taking into consideration how long each job has been waiting alonside its cost could help prevent this. I found this interesting since I mainly focused on the overall completion time rather than how long indiviaul jobs were waiting.

Cesar Lopez: 

His approach: 


He fixed the three main issues and used worker activity charts to visualize the results throughout his cycles. He experimented with First Fit but noticed that CPU jobs were being left behind. His final approach uses two separate queues that prioritize CPU jobs and achieved a 9.22% improvement.

Feedback I gave him:

I liked his use of charts and found his two queue approach pretty similar to mine since we both prioritize CPU jobs. I suggested checking for overlapping execution times in his concurrency test instead of relying on a fixed time limit since performance can vary depending on the computer.


Feedback on my approach: 

A suggestion Cesar gave me is to run each benchmark several times and calculate an average since the workloads are randomly generated. This would give me a better idea of how consistent my improvements actually are. Another suggestion he gave me was to prioritize longer jobs earlier which is something I had briefly considered towards the end of cycle 5 but didnt get around to implementing.


Step 4: Reflections 

This project was a little challenging because it is on concurrency and we had been going over it in class but it was one of the harder topics that I think we covered. Breaking down the problems and fixing them one by one was what made it more manageable. This project also showed how important it is to make sure you create tests for all the needs of the client because we had gotten to a point where all tests were passing but the program was still not meeting all the requirements of the client. If I had more time Id like to experiment with job duration and waiting time when deciding which jobs to dispatch. Id also run more benchmarks and compare the average results instead of relying on individual runs. Overall I feel more comfortable with concurrency than I did before and I think working through the cycles helped me actually understand the problems rather than just focusing on getting the program to work.

