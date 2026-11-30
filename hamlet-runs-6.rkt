
#lang racket

;; HAMLET-RUNS-6
;; This version investigates how often words from the Hamlet
;; dictionary occur consecutively in randomly generated text.
;;
;; It counts all runs of two or more consecutive matching words.
;; Runs of four or more words are also listed separately.
;; The special handling of three-word runs used in earlier
;; versions has been removed.

(define chars "abcdefghijklmnopqrstuvwxyz ")

(define k 10000000000)

;; Read the Hamlet word list.
;; hamlet-words.txt must be in the same directory.

(define hamlet-words
  (let ([h (make-hash)])
    (for ([w (file->lines "hamlet-words.txt")])
      (hash-set! h w #t))
    h))

;; Store matched words and their occurrence counts.

(define match-table (make-hash))

(define total-words 0)

(define cur-chars '())

;; The current run is stored in reverse order.

(define cur-run-words '())

;; Store the number of runs of each length.

(define run-counts (make-hash))

;; Store all runs of four or more words.

(define long-runs '())

;; Keep track of the longest run found so far.

(define longest-run '())

;; Process a completed run.

(define (flush-run!)
  (define len (length cur-run-words))

  (when (>= len 2)
    (define words (reverse cur-run-words))

    ;; Increment the count for this run length.

    (hash-update! run-counts len add1 0)

    ;; Save runs of four or more words.

    (when (>= len 4)
      (set! long-runs
            (cons words long-runs)))

    ;; Update the longest run if necessary.

    (when (> len (length longest-run))
      (set! longest-run words)))

  (set! cur-run-words '()))

;; Process a completed word.

(define (process-word! word)

  (set! total-words (add1 total-words))

  (define is-match
    (hash-has-key? hamlet-words word))

  (when is-match
    (hash-update! match-table word add1 0))

  (if is-match
      (set! cur-run-words
            (cons word cur-run-words))
      (flush-run!)))

;; Generate random text and process its words.

(time
 (for ([i (in-range k)])

   (define ch
     (string-ref chars
                 (random (string-length chars))))

   (if (char=? ch #\space)

       (unless (null? cur-chars)
         (process-word!
          (list->string (reverse cur-chars)))
         (set! cur-chars '()))

       (set! cur-chars (cons ch cur-chars))))

 ;; Process the final word if the text does not end with a space.

 (unless (null? cur-chars)
   (process-word!
    (list->string (reverse cur-chars))))

 ;; Finish the final run.

 (flush-run!))

;; GENERAL RESULTS

(displayln "")

(displayln (format "Number of generated characters (k): ~a" k))

(displayln (format "Total number of words: ~a" total-words))

(displayln
 (format "Number of unique words in the Hamlet dictionary: ~a"
         (hash-count hamlet-words)))

(displayln
 (format "Number of unique matched words: ~a"
         (hash-count match-table)))

(displayln
 (format "Total number of matches (including repetitions): ~a"
         (apply + (hash-values match-table))))

;; GROUP MATCHED WORDS BY LENGTH

(displayln "")

(displayln "Matches by word length:")

(define by-length (make-hash))

(for ([pair (hash->list match-table)])

  (define len (string-length (car pair)))
  (define cnt (cdr pair))

  (define cur
    (hash-ref by-length len (cons 0 0)))

  (hash-set! by-length len
             (cons (add1 (car cur))
                   (+ (cdr cur) cnt))))

(for ([len (sort (hash-keys by-length) <)])

  (define entry (hash-ref by-length len))

  (displayln
   (format "  ~a letters: ~a unique words, ~a total matches"
           len (car entry) (cdr entry))))

;; SUMMARY OF RUN LENGTHS

(displayln "")

(displayln "Run counts by length:")

(for ([len (sort (hash-keys run-counts) <)])

  (displayln
   (format "  ~a-word runs: ~a"
           len (hash-ref run-counts len))))

;; RUNS OF FOUR OR MORE WORDS

(displayln "")

(displayln "Runs of four or more words:")

(if (null? long-runs)

    (displayln "No runs of four or more words found.")

    (for ([r (reverse long-runs)])
      (displayln
       (format "~a words: ~a"
               (length r)
               (string-join r " ")))))

(displayln
 (format "Total number of runs of four or more words: ~a"
         (length long-runs)))

;; LONGEST RUN

(displayln "")

(displayln "Longest run:")

(if (null? longest-run)

    (displayln "No run of two or more consecutive words found.")

    (begin
      (displayln
       (format "Length: ~a words"
               (length longest-run)))

      (displayln
       (string-join longest-run " "))))
