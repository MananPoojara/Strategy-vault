"""Self-check of build_rolls.py: a re-dated expiry (days.csv 06-28, bhavcopy 06-29) and a days.csv hole over one contract."""
import os, subprocess, sys, tempfile, csv, datetime
H = os.path.dirname(os.path.abspath(__file__))
with tempfile.TemporaryDirectory() as d:
    def bhav(day, rows):
        open(f'{d}/{day}.csv', 'w').write('Date,ExpiryDate,Instrument,Symbol,Close\n' + ''.join(f'{day},{e},FUTIDX,{s},{c}\n' for s in ('NIFTY', 'BANKNIFTY') for e, c in rows))
    bhav('2023-05-25', [('2023-05-25', 100), ('2023-06-29', 110)])
    bhav('2023-06-28', [('2023-06-28', 120), ('2023-07-27', 125)])
    bhav('2023-07-27', [('2023-07-27', 130), ('2023-08-31', 138)])
    for t in ('NIFTY_50', 'NIFTYBANK'):
        open(f'{d}/{t}.FUT1.days.csv', 'w').write('Date,expiry\n2023-05-02,2023-05-25\n2023-06-01,2023-06-28\n2023-08-01,2023-08-31\n')
    subprocess.run([sys.executable, '-I', f'{H}/build_rolls.py', d, d, d], check=True, capture_output=True)
    got = [(r['old_expiry'], r['new_expiry'], r['old_close'], r['new_close']) for r in csv.DictReader(open(f'{d}/NIFTY_50.FUT1.rolls.csv'))]
    assert got == [('2023-05-25', '2023-06-28', '100', '110'), ('2023-06-28', '2023-07-27', '120', '125'), ('2023-07-27', '2023-08-31', '130', '138')], got
    # nightly mode (R4 #703): a second run changes nothing; a file whose old row would change stays as it is, with an ALERT
    run = lambda: subprocess.run([sys.executable, '-I', f'{H}/build_rolls.py', d, d, d], capture_output=True, text=True)
    f = f'{d}/NIFTY_50.FUT1.rolls.csv'; full = open(f).read()
    r = run(); assert r.returncode == 0 and open(f).read() == full and 'ALERT NIFTY_50 the last pair runs out on 2023-08-31' in r.stdout, r.stdout
    open(f, 'w').write(''.join(full.splitlines(True)[:-1])); assert run().returncode == 0 and open(f).read() == full, 'a new row is appended'
    # nothing new in days.csv: the bhavcopies are not read; a new expiry without a pair: ALERT, file untouched
    for t in ('NIFTY_50', 'NIFTYBANK'): open(f'{d}/{t}.FUT1.days.csv', 'a').write('2023-10-02,2023-10-26\n')
    r = run(); assert r.returncode == 1 and open(f).read() == full and 'ALERT NO PAIR NIFTY_50' in r.stdout, r.stdout
    # the alert counts weekdays, not calendar days: 8 left warns, 9 does not (R4 #732)
    def ahead(n):
        x = datetime.date.today()
        while n:
            x += datetime.timedelta(1); n -= x.weekday() < 5
        return x.isoformat()
    for n, warns in ((8, True), (9, False)):
        for t in ('NIFTY_50', 'NIFTYBANK'):
            open(f'{d}/{t}.FUT1.days.csv', 'w').write(f'Date,expiry\n2023-05-25,2023-05-25\n2023-05-26,{ahead(n)}\n')
            open(f'{d}/{t}.FUT1.rolls.csv', 'w').write(f'date,old_expiry,new_expiry,old_close,new_close,source\n2023-05-25,2023-05-25,{ahead(n)},1,2,x\n')
        r = run(); assert r.returncode == 0 and ('ALERT' in r.stdout) == warns, (n, r.stdout)
print('ok')
