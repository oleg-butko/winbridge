"""An original Active-session probe, not future-schema admission authority."""
import copy
import hashlib
import json

TRUE=('capturedUnderExclusiveLock','recheckedUnderExclusiveLock','duplicateSessionRefused',
      'configWritesDenied','workerAuthorityUnchanged','cleanupVerified')
FALSE=('updaterAdmissionProved','futureSchemaProved')

def need(condition,message):
    if not condition:raise ValueError(message)

def verify(p,worker,generation,context,request):
    need(set(p)==set(TRUE+FALSE+('schemaVersion','kind','worker','generation','context',
         'requestSha256','excludedReaderSqliteCode')),'Unknown/missing original-session proof fields')
    need(type(p['schemaVersion']) is int and p['schemaVersion']==1
         and p['kind']=='original_updater_session_probe','Wrong original-session proof contract')
    need(p['worker']==worker and p['generation']==generation and p['context']==context,
         'Original session differs from the actual Active worker')
    raw=json.dumps(request,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
    need(p['requestSha256']==hashlib.sha256(raw).hexdigest(),'Original session request changed')
    need(type(p['excludedReaderSqliteCode']) is int and p['excludedReaderSqliteCode'] in (5,6),
         'No physical excluded SQLite reader')
    need(all(p[k] is True for k in TRUE) and all(p[k] is False for k in FALSE),
         'Missing original session custody/cleanup or overbroad future-schema claim')

def audit(p,*binding):
    verify(p,*binding)
    changes=[(k,False)for k in TRUE]+[(k,True)for k in FALSE]+[
        ('schemaVersion',True),('worker/birth','0'),('generation','foreign'),
        ('context/journalIncarnation','foreign'),('requestSha256','0'*64),
        ('excludedReaderSqliteCode',True),('excludedReaderSqliteCode',0)]
    for path,value in changes:
        bad=copy.deepcopy(p);node=bad;parts=path.split('/')
        for part in parts[:-1]:node=node[part]
        need(type(node[parts[-1]])!=type(value) or node[parts[-1]]!=value,'No-op session mutation')
        node[parts[-1]]=value
        try:verify(bad,*binding)
        except (ValueError,KeyError,TypeError):continue
        raise ValueError('Original session reader accepted '+path)
    return dict(originalSessionProved=True,negativeAudits=len(changes),futureSchemaProved=False)
